//! The Windows app around the core: one window, and the few things only the computer can do.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod awake;
mod fence;
mod keys;
mod phone;
mod play;
mod updates;

use fence::Fenced;
use prometheus_core::agent::runner::Runner;
use prometheus_core::models::Addresses;
use prometheus_core::preview::{Previews, NO_CALLS};
use prometheus_core::problem::{Problem, Result};
use prometheus_core::{App, Config};
use prometheus_line::Ways;
use prometheus_phone::{tailscale::Tailscale, Phones};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::http;
use tauri::ipc::Invoke;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewWindow, Wry};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_window_state::StateFlags;
use updates::Calls;

/// The core, or the reason it could not open the saved data. The window opens either way, to say so.
type Core = Result<App>;

fn core(c: &Core) -> Result<&App> {
    c.as_ref().map_err(Clone::clone)
}

/// What a screen asks for, this one or the one of a phone.
async fn asked(app: &AppHandle, name: &str, args: Value) -> Result<Value> {
    if name == "install_update" {
        return updates::install(app.clone()).await.map(|()| Value::Null);
    }
    let calls = app.state::<Calls>();
    let _running = calls.begin()?;
    core(app.state::<Core>().inner())?.call(name, args).await
}

#[tauri::command]
async fn call(app: AppHandle, phones: State<'_, Arc<Phones>>, name: String, args: Value) -> Result<Value> {
    let answer = asked(&app, &name, args).await?;
    phones.called(&name);
    Ok(answer)
}

/// Asks where to save, then writes everything there. None when the person changed their mind.
#[tauri::command]
async fn export(calls: State<'_, Calls>, app: AppHandle, core_: State<'_, Core>) -> Result<Option<usize>> {
    let _running = calls.begin()?;
    let (send, chosen) = tokio::sync::oneshot::channel();
    app.dialog().file().set_file_name("Prometheus chats.zip").add_filter("Zip", &["zip"]).save_file(move |p| drop(send.send(p)));
    let Some(path) = chosen.await.ok().flatten().and_then(|p| p.into_path().ok()) else { return Ok(None) };
    core(&core_)?.export(&path).await.map(Some)
}

#[tauri::command]
async fn import_export(calls: State<'_, Calls>, app: AppHandle, core_: State<'_, Core>) -> Result<Option<bool>> {
    let _running = calls.begin()?;
    let (send, chosen) = tokio::sync::oneshot::channel();
    app.dialog().file().add_filter("Zip", &["zip"]).pick_file(move |p| drop(send.send(p)));
    let Some(path) = chosen.await.ok().flatten().and_then(|p| p.into_path().ok()) else { return Ok(None) };
    core(&core_)?.import_export(&path).await.map(Some)
}

/// Asks where to save a file from the side panel. False when the person changed their mind.
/// The place always comes from this window, never from the screen.
#[tauri::command]
async fn save_text(calls: State<'_, Calls>, app: AppHandle, name: String, text: String, binary: Option<bool>) -> Result<bool> {
    let bytes = if binary == Some(true) { prometheus_core::document_bytes(&text)? } else { text.into_bytes() };
    let _running = calls.begin()?;
    let (send, chosen) = tokio::sync::oneshot::channel();
    app.dialog().file().set_file_name(name).save_file(move |p| drop(send.send(p)));
    let Some(path) = chosen.await.ok().flatten().and_then(|p| p.into_path().ok()) else { return Ok(false) };
    if binary == Some(true) {
        use std::io::Write;
        let mut file = std::fs::File::create_new(&path)?;
        if let Err(e) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
            drop(file);
            let _ = std::fs::remove_file(path);
            return Err(e.into());
        }
    } else {
        std::fs::write(path, bytes)?;
    }
    Ok(true)
}

/// Lets the person choose a folder in a window of Windows. None when they changed their mind.
async fn ask_folder(app: &AppHandle, first: Option<&Path>) -> Option<PathBuf> {
    let (send, chosen) = tokio::sync::oneshot::channel();
    let mut window = app.dialog().file();
    if let Some(first) = first {
        window = window.set_directory(first);
    }
    window.pick_folder(move |p| drop(send.send(p)));
    chosen.await.ok().flatten()?.into_path().ok()
}

/// Asks for the folder the coding agent may work in.
#[tauri::command]
async fn choose_folder(calls: State<'_, Calls>, app: AppHandle, core_: State<'_, Core>, id: String) -> Result<Option<Value>> {
    let _running = calls.begin()?;
    let now = core(&core_)?.folder_of(&id)?;
    let Some(path) = ask_folder(&app, now.as_ref().map(Path::new)).await else { return Ok(None) };
    core(&core_)?.set_folder(&id, &path).map(Some)
}

/// Asks where a repository from GitHub goes, and puts it there for a project.
#[tauri::command]
async fn download_repo(calls: State<'_, Calls>, app: AppHandle, core_: State<'_, Core>, id: String, repo: String) -> Result<Option<Value>> {
    let _running = calls.begin()?;
    let now = if id.is_empty() { None } else { core(&core_)?.folder_of(&id)? };
    let beside = now.as_ref().and_then(|f| Path::new(f).parent());
    let Some(parent) = ask_folder(&app, beside).await else { return Ok(None) };
    core(&core_)?.download_repo(&id, &repo, &parent).await.map(Some)
}

/// Shows the folder of a project, or of what a chat builds, in the file explorer.
#[tauri::command]
fn open_folder(app: AppHandle, core_: State<'_, Core>, id: String) -> Result<()> {
    let folder = core(&core_)?.folder_to_open(&id)?.ok_or_else(|| Problem::new("folder_missing"))?;
    app.opener().open_path(folder, None::<&str>).map_err(|e| Problem::new("folder_missing").detail(e.to_string()))
}

/// Opens a page, a picture or a text the agent made.
#[tauri::command]
fn open_file(app: AppHandle, core_: State<'_, Core>, id: String, path: String) -> Result<()> {
    let file = core(&core_)?.file_of(&id, &path)?;
    app.opener().open_path(file.to_string_lossy(), None::<&str>).map_err(|e| Problem::new("not_found").detail(e.to_string()))
}

/// Whether the agent can run programs: the fence around them is on. `turn` asks for that, or for taking it down.
#[tauri::command]
async fn programs(calls: State<'_, Calls>, fenced: State<'_, Arc<Fenced>>, turn: Option<bool>) -> Result<bool> {
    let _running = calls.begin()?;
    let fenced = fenced.inner().clone();
    let work = tokio::task::spawn_blocking(move || match turn {
        Some(on) => fenced.turn(on),
        None => Ok(fenced.ready()),
    });
    work.await.unwrap_or_else(|e| Err(Problem::new("fence").detail(e.to_string())))
}

/// Makes the taskbar button blink when something waits for the person and they look elsewhere.
#[tauri::command]
fn call_back(window: WebviewWindow) {
    let _ = window.request_user_attention(Some(tauri::UserAttentionType::Informational));
}

const PREVIEW: &str = if cfg!(windows) { "http://preview.localhost" } else { "preview://localhost" };

/// Keeps a web page for the sealed preview and returns its address. See `App::preview` for `ask`.
#[tauri::command]
fn preview(core_: State<'_, Core>, pages: State<'_, Previews>, page: String, ask: Option<String>) -> Result<String> {
    Ok(format!("{PREVIEW}/{}", core(&core_)?.preview(&pages, &page, ask.as_deref())))
}

fn sealed_page(app: &AppHandle, address: &http::Uri) -> http::Response<Vec<u8>> {
    let Some(found) = app.state::<Previews>().answer(address.path(), PREVIEW, |file| phone::screen_file(app, file)) else {
        return http::Response::builder().status(404).body(vec![]).expect("fixed headers");
    };
    found.headers.iter().fold(http::Response::builder(), |r, (name, value)| r.header(*name, value)).body(found.body).expect("fixed headers")
}

/// Only the desktop can inspect filenames and create a manual database copy.
#[tauri::command]
fn second_status(core_: State<'_, Core>) -> Result<Value> {
    core(&core_)?.second_status()
}

#[tauri::command]
async fn second_folder(calls: State<'_, Calls>, app: AppHandle, core_: State<'_, Core>, remove: bool) -> Result<Value> {
    let _running = calls.begin()?;
    let core = core(&core_)?;
    if remove { return core.second_folder(None).await; }
    match ask_folder(&app, None).await {
        Some(path) => core.second_folder(Some(path)).await,
        None => core.second_status(),
    }
}

#[tauri::command]
async fn retry_second(calls: State<'_, Calls>, core_: State<'_, Core>, name: String) -> Result<Value> {
    let _running = calls.begin()?;
    core(&core_)?.retry_second(name).await
}

#[tauri::command]
async fn test_second(calls: State<'_, Calls>, core_: State<'_, Core>) -> Result<Value> {
    let _running = calls.begin()?;
    core(&core_)?.test_second().await
}

#[tauri::command]
fn saved_copies(core_: State<'_, Core>) -> Result<Value> {
    Ok(core(&core_)?.saved_copies())
}

#[tauri::command]
async fn check_copy(calls: State<'_, Calls>, core_: State<'_, Core>, selected: Option<String>) -> Result<Value> {
    let _running = calls.begin()?;
    core(&core_)?.check_copy(selected).await
}

/// Goes back to one of the copies. The next start does it, see core/src/backup/back.rs.
#[tauri::command]
async fn use_copy(calls: State<'_, Calls>, app: AppHandle, core_: State<'_, Core>, selected: String) -> Result<()> {
    let _running = calls.begin()?;
    core(&core_)?.use_copy(selected).await?;
    app.request_restart();
    Ok(())
}

#[tauri::command]
fn open_copies(app: AppHandle, core_: State<'_, Core>) -> Result<()> {
    let dir = core(&core_)?.copies_dir();
    std::fs::create_dir_all(dir)?;
    app.opener().open_path(dir.to_string_lossy(), None::<&str>).map_err(|e| Problem::new("files").detail(e.to_string()))
}

/// Shows the folder with everything Prometheus saved, also when it could not be opened.
#[tauri::command]
fn open_data(app: AppHandle) -> Result<()> {
    let folder = app.path().app_data_dir().map_err(|_| Problem::new("files"))?;
    app.opener().open_path(folder.to_string_lossy(), None::<&str>).map_err(|e| Problem::new("files").detail(e.to_string()))
}

/// Puts damaged data that no copy could replace into a folder of its own, and starts again with nothing.
/// Data that can be opened, or that only waits for a newer Prometheus, is never touched.
#[tauri::command]
fn start_fresh(app: AppHandle, core_: State<'_, Core>) -> Result<()> {
    if !matches!(core_.inner(), Err(p) if p.code == "nothing_to_restore") {
        return Err(Problem::new("not_damaged"));
    }
    let folder = app.path().app_data_dir().map_err(|_| Problem::new("files"))?;
    prometheus_core::backup::put_aside(&folder)?;
    app.request_restart();
    Ok(())
}

/// Closes Prometheus and opens it again, to try once more after the data could not be opened.
#[tauri::command]
fn start_again(app: AppHandle) {
    app.request_restart();
}

/// Links come from what a model wrote, so only web and mail addresses are ever opened.
#[tauri::command]
fn open_link(app: AppHandle, url: String) -> Result<()> {
    if !["https://", "http://", "mailto:"].iter().any(|s| url.to_lowercase().starts_with(s)) {
        return Err(Problem::new("bad_link"));
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| Problem::new("bad_link").detail(e.to_string()))
}

#[tauri::command]
fn ready(window: WebviewWindow) {
    let _ = window.show();
    let _ = window.set_focus();
    // lets the check after each build see that the screen really came up
    if let Some(file) = std::env::var_os("PROMETHEUS_READY_FILE") {
        let _ = std::fs::write(file, "ready");
    }
}

#[tauri::command]
fn minimize(window: WebviewWindow) {
    let _ = window.minimize();
}

#[tauri::command]
fn maximize(window: WebviewWindow) {
    let _ = if window.is_maximized().unwrap_or(false) { window.unmaximize() } else { window.maximize() };
}

#[tauri::command]
fn close(window: WebviewWindow) {
    let _ = window.close();
}

/// Lets the check after each build look inside a window, with the very arguments people get.
fn check_port() -> Option<u16> {
    std::env::var("PROMETHEUS_CHECK_PORT").ok()?.parse().ok()
}

fn open_to_checks(context: &mut tauri::Context) {
    let Some(port) = check_port() else { return };
    for window in &mut context.config_mut().app.windows {
        let args = window.additional_browser_args.get_or_insert_default();
        args.push_str(&format!(" --remote-debugging-port={port}"));
    }
}

/// Only Prometheus's own screen gets anything done here, never the window of an app the agent made.
fn from_the_screen(all: impl Fn(Invoke<Wry>) -> bool) -> impl Fn(Invoke<Wry>) -> bool {
    move |asked| {
        if asked.message.webview_ref().label() == play::SCREEN {
            return all(asked);
        }
        asked.resolver.reject("not from here");
        true
    }
}

fn main() {
    let mut context = tauri::generate_context!();
    open_to_checks(&mut context);
    tauri::Builder::default()
        // a second start brings the open window forward: two apps on the same data would disturb each other
        .plugin(tauri_plugin_single_instance::init(|app, _, _| phone::show(app)))
        .plugin(tauri_plugin_window_state::Builder::default().with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED).with_filter(|label| label == play::SCREEN).build())
        .plugin(tauri::plugin::Builder::<_, ()>::new("no-calls").js_init_script_on_all_frames(NO_CALLS).build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Previews::default())
        .manage(phone::StaysOn::default())
        .manage(play::Folders::default())
        .manage(Calls::default())
        .on_window_event(|window, event| {
            phone::closing(window, event);
            play::closed(window, event);
        })
        .register_uri_scheme_protocol("play", |context, request| play::file(context.app_handle(), context.webview_label(), request.uri()))
        .register_uri_scheme_protocol("preview", |context, request| sealed_page(context.app_handle(), request.uri()))
        .setup(|app| {
            let handle = app.handle().clone();
            let folder = app.path().app_data_dir()?;
            let updates = updates::new(&handle, app.path().app_local_data_dir()?.join("updates"));
            if updates.at_start(&folder) {
                // the installer opens the new version as soon as this one is gone
                std::process::exit(0);
            }
            let fenced = Arc::new(Fenced::new(Arc::new(keys::WindowsKeys), folder.clone()));
            app.manage(fenced.clone());
            let phones = Phones::new(Arc::new(keys::WindowsKeys), Ways::Everywhere, Arc::new(Tailscale::default()), Arc::new(move |e| drop(handle.emit_to("main", "core", e))));
            app.manage(phones.clone());
            let (hears, windows, files) = (phones.clone(), app.handle().clone(), app.handle().clone());
            // where people look for what they made. Without such a folder, in the one of the person
            let documents = app.path().document_dir().or_else(|_| app.path().home_dir())?;
            let config = Config {
                folder,
                builds: documents.join("Prometheus"),
                secrets: Arc::new(keys::WindowsKeys),
                addresses: Addresses::default(),
                tell: Arc::new(move |e| {
                    play::heard(&windows, &e);
                    hears.heard(e);
                }),
                tools: vec![],
                runner: Some(fenced),
                screen: Arc::new(move |file| phone::screen_file(&files, file)),
                updates: updates.clone(),
            };
            let core: Core = tauri::async_runtime::block_on(async { App::open(config) });
            let opened = core.is_ok();
            app.manage(core);
            if opened {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    if let Ok(core) = handle.state::<Core>().inner() {
                        play::tidy(&handle, core);
                    }
                });
                updates::keep_looking(app.handle(), updates);
                awake::keep(app.handle().clone());
                let home = Arc::new(phone::Pc::new(app.handle().clone()));
                // when the password store can't be read, no phone comes in, and everything else goes on
                let _ = tauri::async_runtime::block_on(async { phones.open(home) });
            }
            Ok(())
        })
        .invoke_handler(from_the_screen(tauri::generate_handler![call, export, import_export, save_text, choose_folder, download_repo, open_folder, open_file, programs, call_back, preview, second_folder, second_status, retry_second, test_second, saved_copies, check_copy, use_copy, open_copies, open_data, start_fresh, start_again, open_link, ready, minimize, maximize, close, phone::phones, play::play]))
        .build(context)
        .expect("the window could not be made")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                tauri::async_runtime::block_on(app.state::<Arc<Phones>>().close());
                if let Ok(core) = app.state::<Core>().inner() {
                    tauri::async_runtime::block_on(core.close());
                }
            }
        });
}
