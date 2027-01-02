#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod antics;
mod app;
mod arcade;
mod aside;
mod body;
mod bond;
mod breed;
mod card;
mod cat;
mod clock;
mod clockwork;
mod cloth;
mod coin;
mod config;
mod decor;
mod diary;
mod diorama;
mod dress;
mod faces;
mod figure;
mod gift;
mod glyphs;
mod goods;
mod guests;
mod guide;
mod hare;
mod heap;
mod icons;
mod kitchen;
mod layer;
mod life;
mod mind;
mod nest;
mod notice;
mod pantry;
mod park;
mod paw;
mod pen;
mod pet;
mod plug;
mod pose;
mod prefs;
mod props;
mod purse;
mod qte;
mod room;
mod sheet;
mod shop;
mod show;
mod skits;
mod solid;
mod sys;
mod temper;
mod tip;
mod toybox;
mod toys;
mod trick;
mod tune;
mod twin;
mod update;
mod ware;
mod whims;
mod will;
mod words;
mod world;

use windows::core::*;
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const HELP: &str = "catio [option]
  (nothing)      let the cat out and open its card; the first time, choose one
  --settings     its settings
  --quit         call the cat in
  --sleep        to sleep, until somebody wakes it; --visit somebody drops by;
                 --stroll a walk in front of the bar; --faces all it can do, to choose from;
                 --toys the toy box; --hide behind the icon of an app
  --mind         what it is like, and what it has learned from you
  --plug         tell Smooth about it, as an add-on; --unplug takes that back
  --plugin       how Smooth starts it: no tray icon, and it ends with Smooth
  --quiet        only the cat, without its card
  --test         a second cat beside yours, to try the little games as often as you like; it keeps
                 its things in a folder of its own. --test --quit calls it in again
  --draw FOLDER [menus]  pictures of all breeds and poses, or only of the menus
  --draw-room FOLDER [fine] [NAME ...]  the pictures the playroom is made of
  --version";

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--test") {
        args.remove(0);
        config::test();
    }
    let first = args.first().map_or("", |s| s.as_str());
    if !matches!(first, "" | "--settings" | "--quiet" | "--plugin") {
        // A program without a console can still write to the one it was started from.
        let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let done = match first {
        "" | "--settings" => {
            let what = if first.is_empty() { app::CARE } else { app::SETTINGS };
            if app::call(what) {
                return;
            }
            app::run(false, Some(what))
        }
        // With Windows: the cat alone, nothing in the way.
        "--quiet" => {
            if app::running() {
                return;
            }
            app::run(false, None)
        }
        "--plugin" => {
            if app::call(app::PLUGIN) {
                return;
            }
            app::run(true, None)
        }
        "--quit" => {
            app::call(app::QUIT);
            Ok(())
        }
        "--sleep" | "--visit" | "--stroll" | "--faces" | "--toys" | "--hide" | "--park" => {
            app::call(
                [app::SLEEP, app::VISIT, app::STROLL, app::FACES, app::TOYS, app::HIDE, app::PARK][["--sleep", "--visit", "--stroll", "--faces", "--toys", "--hide", "--park"].iter().position(|a| *a == first).unwrap()],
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
            .and_then(|_| faces::Faces::draw(&args[1]))
            .and_then(|_| toybox::Toybox::draw(&args[1]))
            .and_then(|_| shop::Shop::draw(&args[1]))
            .and_then(|_| card::Card::draw(&args[1]))
            .and_then(|_| paw::Paw::draw(&args[1]))
            .and_then(|_| coin::Coins::draw(&args[1]))
            .and_then(|_| heap::Heap::draw(&args[1]))
            .and_then(|_| tip::Tip::draw(&args[1]))
            .and_then(|_| notice::Card::draw(&args[1]))
            .and_then(|_| guide::Guide::draw(&args[1])),
        "--draw" if args.get(2).is_some_and(|a| a == "tricks") => room::Room::tricks(&args[1], &args[3..]).and_then(|_| tune::draw(&args[1])),
        "--draw" if args.get(2).is_some_and(|a| a == "goods") => diorama::goods(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "park") => park::Park::draw(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "signs") => sheet::signs(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "breeds") => sheet::models(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "hare") => sheet::hare(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "figures") => sheet::figures(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "fed") => sheet::fed(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "young") => sheet::young(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "worn") => sheet::worn(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "memes") => sheet::famous(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "lying") => sheet::lies(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "icon") => sheet::icon(&args[1]),
        "--draw" if args.get(2).is_some_and(|a| a == "hiding") => sheet::hiding(&args[1]),
        "--draw" => sheet::all(args.get(1).map_or(".", |s| s.as_str())),
        "--draw-room" => {
            let rest: Vec<&str> = args.iter().skip(2).map(|a| a.as_str()).filter(|a| *a != "fine").collect();
            sheet::rooms(args.get(1).map_or(".", |s| s.as_str()), args.iter().any(|a| a == "fine"), &rest)
        }
        "--version" => {
            println!("Catio {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        // Only Catio itself asks for that, in the middle of an update.
        "--handover" => {
            update::hand_over(args.get(1).and_then(|p| p.parse().ok()).unwrap_or(0), args.get(2).map_or("--quiet", |s| s.as_str()));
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
        fail(first, &e.message());
    }
}

fn fail(first: &str, why: &str) -> ! {
    eprintln!("{why}");
    if matches!(first, "" | "--settings") {
        unsafe { MessageBoxW(None, &HSTRING::from(why), w!("Catio"), MB_ICONERROR) };
    }
    std::process::exit(1);
}
