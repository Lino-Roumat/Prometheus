//! One round at a time. Dropping this future interrupts the HTTP request or the backoff.
//! No tool is executed here. A completed round is never replayed.
use super::{once, Ended, Piece, Request};
use crate::problem::{Problem, Result};
use std::time::Duration;
use tokio::time::{sleep, Instant};

pub(super) async fn stream(r: &Request, on: &mut (dyn FnMut(Piece) + Send)) -> Result<Ended> {
    bounded(r, on, Duration::from_secs(120)).await
}

async fn bounded(r: &Request, on: &mut (dyn FnMut(Piece) + Send), idle: Duration) -> Result<Ended> {
    let mut uncertain = false;
    for attempt in 0..=2 {
        let (progress, mut heard) = tokio::sync::watch::channel(None);
        let result = {
            let mut forward = |piece| {
                if matches!(&piece, Piece::Text(t) | Piece::Thinking(t) if t.is_empty()) { return; }
                progress.send_replace(Some(Instant::now()));
                on(piece);
            };
            let answer = once(r, &mut forward);
            tokio::pin!(answer);
            let timer = sleep(idle);
            tokio::pin!(timer);
            loop {
                tokio::select! {
                    result = &mut answer => break result,
                    _ = heard.changed() => {
                        if let Some(time) = *heard.borrow_and_update() { timer.as_mut().reset(time + idle); }
                    }
                    _ = &mut timer => return Err(Problem::new("cloud_silent")),
                }
            }
        };
        match result {
            Err(p) if attempt < 2 && heard.borrow().is_none() && matches!(p.code.as_str(),
                "unreachable" | "connection_lost" | "limit_reached" | "server_error" | "timed_out") => {
                uncertain |= matches!(p.code.as_str(), "connection_lost" | "timed_out");
                sleep(Duration::from_millis(500 << attempt)).await;
            }
            Ok(mut end) => {
                if uncertain { end.credit_nanos = None; }
                return Ok(end);
            }
            // Once output began, even a late "tools unsupported" error must not trigger
            // the chat's fallback to another request without tools.
            Err(p) if heard.borrow().is_some() && p.code == "server_error" => return Err(Problem::new("connection_lost")),
            Err(p) => return Err(p),
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests;
