#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod antics;
mod app;
mod breed;
mod cat;
mod clockwork;
mod config;
mod diorama;
mod faces;
mod follow;
mod guests;
mod icons;
mod layer;
mod life;
mod menu;
mod mind;
mod nest;
mod pen;
mod plug;
mod pose;
mod props;
mod room;
mod sheet;
mod skits;
mod solid;
mod sys;
mod temper;
mod toybox;
mod toys;
mod ware;
mod words;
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
                 --stroll a walk in front of the bar; --faces all it can do, to choose from;
                 --toys the toy box; --hide behind the icon of an app
  --mind         what it is like, and what it has learned from you
  --plug         tell Smooth about it, as an add-on; --unplug takes that back
  --plugin       how Smooth starts it: no tray icon, and it ends with Smooth
  --quiet        only the cat, without its room
  --draw FOLDER [menus]  pictures of all breeds and poses, or only of the menus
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
        "--sleep" | "--visit" | "--stroll" | "--faces" | "--toys" | "--hide" => {
            app::call(
                [app::SLEEP, app::VISIT, app::STROLL, app::FACES, app::TOYS, app::HIDE][["--sleep", "--visit", "--stroll", "--faces", "--toys", "--hide"].iter().position(|a| *a == first).unwrap()],
            );
            Ok(())
        }
        "--mind" => {
            println!("{}", config::mind().map_or_else(|| "It has not met you yet.".into(), |m| m.tell()));
            Ok(())
        }
        "--plug" | "--unplug" => plug::plug(first == "--plug").map_err(|e| Error::new(windows::Win32::Foundation::E_FAIL, e.to_string())),
        "--draw" if args.get(2).is_some_and(|a| a == "menus") => room::Room::draw(&args[1])
            .and_then(|_| room::Room::stills(&args[1]))
            .and_then(|_| menu::Menu::draw(&args[1]))
            .and_then(|_| faces::Faces::draw(&args[1]))
            .and_then(|_| toybox::Toybox::draw(&args[1])),
        "--draw" if args.get(2).is_some_and(|a| a == "breeds") => sheet::models(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "memes") => sheet::famous(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "lying") => sheet::lies(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "hiding") => sheet::hiding(&args[1]),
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
