use super::*;
use crate::wire::{native, stream, Dialect, Picture, Turn};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

const OK: &str = "data: {\"choices\":[{\"delta\":{\"content\":\"yes\"},\"finish_reason\":\"stop\"}],\"usage\":{\"cost\":0.000123}}\n\ndata: [DONE]\n\n";
const PART: &str = "data: {\"choices\":[{\"delta\":{\"content\":\"kept\"}}]}\n\n";

/// One reply per connection. Status 0 means hold the socket open in silence.
async fn server(replies: Vec<(u16, &'static str)>) -> (String, UnboundedReceiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (send, received) = unbounded_channel();
    tokio::spawn(async move {
        for (status, body) in replies {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut raw = vec![];
            loop {
                if socket.read_buf(&mut raw).await.unwrap() == 0 { return; }
                let request = String::from_utf8_lossy(&raw);
                if let Some((headers, sent)) = request.split_once("\r\n\r\n") {
                    let len = headers.lines().find_map(|s| s.strip_prefix("content-length: ")).unwrap_or("0").parse::<usize>().unwrap();
                    if sent.len() >= len {
                        let _ = send.send(request.to_string());
                        break;
                    }
                }
            }
            if status == 0 {
                socket.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n: ping\n\n").await.unwrap();
                let _ = socket.read_u8().await;
            } else {
                let wire = format!("HTTP/1.1 {status} reply\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len());
                socket.write_all(wire.as_bytes()).await.unwrap();
            }
        }
    });
    (url,received)
}

fn ask(url: String, dialect: Dialect, model: &str) -> Request {
    let mut turn = Turn::new("user","what colour?");
    turn.pictures.push(Picture { mime: "image/png".into(), base64: "cGlj".into() });
    Request { dialect, url, key:Some("private-key".into()), model:model.into(), turns:vec![turn], effort:None, memory:None, max_tokens:None, temperature:None, tools:vec![], no_more_tools:false }
}

#[tokio::test]
async fn busy_twice_then_ok_and_charged_once() {
    let (url, mut requests) = server(vec![(429,"{}"),(503,"{}"),(200,OK)]).await;
    let r = ask(url,Dialect::OpenRouter,"example");
    let mut out = vec![];
    let end = stream(&r,&mut |p| out.push(p)).await.unwrap();
    assert_eq!(end.credit_nanos,Some(123000));
    assert_eq!(out,[Piece::Text("yes".into())]);
    for _ in 0..3 { assert!(requests.recv().await.unwrap().contains("what colour?")); }
}

#[tokio::test]
async fn a_lost_line_before_output_can_be_retried_but_its_charge_is_uncertain() {
    let (url, _) = server(vec![(200,""),(200,OK)]).await;
    let r = ask(url,Dialect::OpenRouter,"example");
    let end = stream(&r,&mut |_| {}).await.unwrap();
    assert_eq!(end.credit_nanos,None);
}

#[tokio::test]
async fn no_replay_after_partial_output_or_an_action() {
    let tool = "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"a\",\"function\":{\"name\":\"write\",\"arguments\":\"{}\"}}]}}]}\n\n";
    for body in [PART,tool] {
        let (url, requests) = server(vec![(200,body),(200,OK)]).await;
        let r = ask(url,Dialect::OpenRouter,"example");
        let mut out = vec![];
        assert_eq!(stream(&r,&mut |p| out.push(p)).await.unwrap_err().code,"connection_lost");
        assert_eq!(requests.len(),1);
        if body == PART { assert_eq!(out,[Piece::Text("kept".into())]); }
        else { assert!(matches!(out.first(),Some(Piece::Calling(_, _)))); }
    }
}

#[tokio::test]
async fn silence_has_a_limit_and_stop_interrupts_backoff() {
    let (url, requests) = server(vec![(0,"")]).await;
    let r = ask(url,Dialect::OpenRouter,"example");
    assert_eq!(bounded(&r,&mut |_| {}, Duration::from_millis(500)).await.unwrap_err().code,"cloud_silent");
    assert_eq!(requests.len(),1);
    let (url, mut requests) = server(vec![(429,"{}"),(200,OK)]).await;
    let r = ask(url,Dialect::OpenRouter,"example");
    {
        let mut on = |_| {};
        let wait = stream(&r,&mut on);
        tokio::pin!(wait);
        tokio::select! {
            _ = &mut wait => panic!("completed before stop"),
            _ = async { requests.recv().await.unwrap(); sleep(Duration::from_millis(50)).await; } => {}
        }
    }
    sleep(Duration::from_millis(550)).await;
    assert!(requests.is_empty());
}

#[tokio::test]
async fn direct_picture_requests_and_native_model_lists() {
    let claude = r#"{"data":[{"id":"claude-sonnet-4","display_name":"Sonnet"}]}"#;
    let gemini = r#"{"models":[{"name":"models/gemini-2.5-flash","supportedGenerationMethods":["generateContent"]},{"name":"models/embed"}]}"#;
    let messages = "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"yes\"}}\n\ndata: {\"type\":\"message_stop\"}\n";
    let generate = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"yes\"}]},\"finishReason\":\"STOP\"}]}\n";
    let responses = "data: {\"type\":\"response.output_text.delta\",\"delta\":\"yes\"}\n\ndata: {\"type\":\"response.completed\",\"response\":{\"status\":\"completed\"}}\n";
    for (dialect, model, list, reply, path, header, picture) in [
        (Dialect::Claude,"claude-sonnet-4",claude,messages,"/messages","x-api-key","/messages/0/content/1/source/data"),
        (Dialect::Gemini,"gemini-2.5-flash",gemini,generate,"/models/gemini-2.5-flash:streamGenerateContent?alt=sse","x-goog-api-key","/contents/0/parts/1/inlineData/data"),
        (Dialect::Responses,"o3","",responses,"/responses","authorization","/input/0/content/1/image_url"),
        (Dialect::OpenAi,"pixtral-large","",OK,"/chat/completions","authorization","/messages/0/content/1/image_url/url"),
    ] {
        let mut replies = vec![(200,reply)];
        if !list.is_empty() { replies.insert(0,(200,list)); }
        let (url, mut requests) = server(replies).await;
        let r = ask(url,dialect,model);
        if !list.is_empty() {
            let models = native::models(&r.url,r.key.as_deref(),dialect==Dialect::Claude).await.unwrap();
            assert_eq!(models["data"][0]["id"],model);
            assert_eq!(models["data"].as_array().unwrap().len(),1);
            let get = requests.recv().await.unwrap();
            assert!(get.starts_with("GET /models HTTP") && get.contains(&format!("{header}: private-key")));
        }
        let mut out = vec![];
        let end = stream(&r,&mut |p| out.push(p)).await.unwrap();
        assert_eq!(out,[Piece::Text("yes".into())]);
        assert_eq!(end.credit_nanos,None);
        let sent = requests.recv().await.unwrap();
        let (headers, body) = sent.split_once("\r\n\r\n").unwrap();
        assert!(headers.starts_with(&format!("POST {path} HTTP")));
        assert!(headers.contains(&format!("{header}: ")) && headers.contains("private-key"));
        assert!(!body.contains("private-key"));
        let v: Value = serde_json::from_str(body).unwrap();
        assert!(v.pointer(picture).unwrap().as_str().unwrap().ends_with("cGlj"));
    }
}

#[tokio::test]
async fn actual_provider_timings_and_first_output_are_kept_separately() {
    let open = "data: {\"choices\":[{\"delta\":{\"content\":\"yes\"},\"finish_reason\":\"stop\"}],\"timings\":{\"prompt_n\":42,\"cache_n\":200,\"prompt_ms\":123.4,\"predicted_ms\":56.7}}\n\ndata: [DONE]\n\n";
    let (url, _) = server(vec![(200, open)]).await;
    let end = stream(&ask(url, Dialect::LlamaCpp, "one"), &mut |_| {}).await.unwrap();
    assert!(end.first_output_ms.is_some());
    assert_eq!(end.read, Some(242));
    assert_eq!(end.timing.prompt_ms, Some(123));
    assert_eq!(end.timing.generation_ms, Some(56));
    assert_eq!(end.timing.evaluated_tokens, Some(42));
    assert_eq!(end.timing.cached_tokens, Some(200));
    let ollama = "{\"message\":{\"content\":\"yes\"}}\n{\"done\":true,\"prompt_eval_count\":123,\"prompt_eval_duration\":1250000000,\"eval_duration\":500000000,\"load_duration\":30000000}\n";
    let (url, _) = server(vec![(200, ollama)]).await;
    let end = stream(&ask(url, Dialect::Ollama, "one"), &mut |_| {}).await.unwrap();
    assert!(end.first_output_ms.is_some());
    assert_eq!(end.read, Some(123));
    assert_eq!(end.timing.prompt_ms, Some(1250));
    assert_eq!(end.timing.generation_ms, Some(500));
    assert_eq!(end.timing.load_ms, Some(30));
    assert_eq!(end.timing.cached_tokens, None);
    assert_eq!(end.timing.evaluated_tokens, None);
    let no_timing = "data: {\"choices\":[{\"delta\":{\"role\":\"assistant\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
    let (url, _) = server(vec![(200, no_timing)]).await;
    let end = stream(&ask(url, Dialect::OpenAi, "one"), &mut |_| {}).await.unwrap();
    assert_eq!(end.timing, crate::wire::ProviderTiming::default());
    assert_eq!(end.first_output_ms, None);
}
