#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod antics;
mod app;
mod breed;
mod cat;
mod config;
mod diorama;
mod guests;
mod layer;
mod life;
mod pen;
mod plug;
mod pose;
mod room;
mod sheet;
mod skits;
mod solid;
mod sys;
mod toys;
mod world;

use windows::core::*;
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const HELP: &str = "purrch [option]
  (nothing)      let the cat out and open its playroom
  --settings     the same
  --quit         call the cat in
  --sleep        to sleep, until somebody wakes it; --visit somebody drops by;
                 --stroll a walk in front of the bar
  --plug         tell Smooth about it, as an add-on; --unplug takes that back
  --plugin       how Smooth starts it: no tray icon, and it ends with Smooth
  --quiet        only the cat, without its room
  --draw FOLDER  pictures of all breeds and poses
  --draw-room FOLDER [fine] [day|night]  the playroom
  --version";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first = args.first().map_or("", |s| s.as_str());
    if !matches!(first, "" | "--settings" | "--quiet" | "--plugin") {
        // A program without a console can still write to the one it was started from.
        let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let done = match first {
        "" | "--settings" => {
            if app::call(app::SETTINGS) {
                return;
            }
            app::run(false, true)
        }
        // With Windows: the cat alone, no room in the way.
        "--quiet" => {
            if app::running() {
                return;
            }
            app::run(false, false)
        }
        "--plugin" => {
            if app::call(app::PLUGIN) {
                return;
            }
            app::run(true, false)
        }
        "--quit" => {
            app::call(app::QUIT);
            Ok(())
        }
        "--sleep" | "--visit" | "--stroll" => {
            app::call([app::SLEEP, app::VISIT, app::STROLL][["--sleep", "--visit", "--stroll"].iter().position(|a| *a == first).unwrap()]);
            Ok(())
        }
        "--plug" | "--unplug" => plug::plug(first == "--plug").map_err(|e| Error::new(windows::Win32::Foundation::E_FAIL, e.to_string())),
        "--draw" => sheet::all(args.get(1).map_or(".", |s| s.as_str())),
        "--draw-room" => sheet::rooms(args.get(1).map_or(".", |s| s.as_str()), args.iter().any(|a| a == "fine"), ["day", "night"].into_iter().find(|n| args.iter().any(|a| a == n))),
        "--version" => {
            println!("Purrch {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "--help" | "-h" | "/?" => {
            println!("{HELP}");
            Ok(())
        }
        other => {
            eprintln!("unknown option: {other}\n{HELP}");
            std::process::exit(2);
        }
    };
    if let Err(e) = done {
        eprintln!("{e}");
        if matches!(first, "" | "--settings") {
            unsafe { MessageBoxW(None, &HSTRING::from(e.message()), w!("Purrch"), MB_ICONERROR) };
        }
        std::process::exit(1);
    }
}
