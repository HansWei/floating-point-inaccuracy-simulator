// Desktop shell for the web build: one window that loads dist/full or dist/demo.
// The game itself is the same HTML/JS as the web version; this file only adds
// file downloads (the "export save" > "download" button) and a self-test mode.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use tauri::webview::{DownloadEvent, PageLoadEvent};
use tauri::{AppHandle, Manager, WebviewWindowBuilder};

// FPIS_SELFTEST=<report file> makes the app play a few clicks, export a save,
// write a JSON report to that file and quit. tools/desktop_selftest.py drives it.
const SELFTEST_ENV: &str = "FPIS_SELFTEST";
const SELFTEST_JS: &str = include_str!("selftest.js");
const SELFTEST_TIMEOUT: Duration = Duration::from_secs(90);

#[derive(Default)]
struct DownloadState {
    path: Option<PathBuf>,
    finished: bool,
    success: bool,
}

struct SelfTest {
    report_path: PathBuf,
    download: Mutex<DownloadState>,
}

fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn write_report(path: &PathBuf, body: &str) {
    if let Err(err) = std::fs::write(path, body) {
        eprintln!("self-test: could not write {}: {err}", path.display());
    }
}

#[tauri::command]
fn selftest_report(app: AppHandle, report: String) {
    let Some(state) = app.try_state::<SelfTest>() else {
        return;
    };
    let download = state.download.lock().unwrap();
    let saved = download
        .path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    let body = format!(
        "{{\"page\": {report}, \"download_finished\": {}, \"download_success\": {}, \"download_text\": {}}}\n",
        download.finished,
        download.success,
        json_string(&saved)
    );
    write_report(&state.report_path, &body);
    app.exit(0);
}

fn main() {
    let selftest = std::env::var_os(SELFTEST_ENV).map(|p| SelfTest {
        report_path: PathBuf::from(p),
        download: Mutex::new(DownloadState::default()),
    });

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![selftest_report])
        .setup(move |app| {
            let selftest_on = selftest.is_some();
            if let Some(state) = selftest {
                let report_path = state.report_path.clone();
                app.manage(state);
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(SELFTEST_TIMEOUT);
                    write_report(&report_path, "{\"error\": \"timed out\"}\n");
                    handle.exit(2);
                });
            }

            let config = app
                .config()
                .app
                .windows
                .first()
                .cloned()
                .ok_or("tauri.conf.json needs one window")?;
            let handle = app.handle().clone();
            WebviewWindowBuilder::from_config(app.handle(), &config)?
                .on_download(move |webview, event| {
                    let selftest = handle.try_state::<SelfTest>();
                    match event {
                        DownloadEvent::Requested { destination, .. } => {
                            // Normal runs keep the default: the user's Downloads folder,
                            // with " (1)" etc. added instead of overwriting.
                            if let Some(state) = &selftest {
                                let dir = state
                                    .report_path
                                    .parent()
                                    .map(PathBuf::from)
                                    .unwrap_or_default();
                                *destination = dir.join("selftest-download.json");
                                state.download.lock().unwrap().path = Some(destination.clone());
                            }
                        }
                        DownloadEvent::Finished { success, .. } => {
                            if let Some(state) = &selftest {
                                let mut d = state.download.lock().unwrap();
                                d.finished = true;
                                d.success = success;
                            }
                            let message = if success {
                                "save.json is in your Downloads folder"
                            } else {
                                "Download is blocked here; copy the text instead."
                            };
                            let _ = webview.eval(format!(
                                "window.fpis && window.fpis.flash && window.fpis.flash({});",
                                json_string(message)
                            ));
                        }
                        _ => {}
                    }
                    true
                })
                .on_page_load(move |window, payload| {
                    if selftest_on && matches!(payload.event(), PageLoadEvent::Finished) {
                        let _ = window.eval(SELFTEST_JS);
                    }
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the app");
}
