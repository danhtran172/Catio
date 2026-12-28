# Purrch

A little 3D cat that lives on the taskbar of Windows 11. It sits in a corner, naps, washes itself, walks along the bar
and jumps from island to island. It runs by itself, on the plain taskbar, or as an add-on of Smooth.

## With the cat

| Do | What happens |
| --- | --- |
| Stroke it with the pointer | It purrs |
| Click it | It answers |
| Hold and drag it | It dangles; let go and it lands on its feet. Shake it and it gets dizzy |
| Right-click it | A small menu, with the way to its playroom |

It looks at the pointer, sometimes hunts it, and is not in the way: clicks beside its fur go through.

## The playroom

Starting Purrch opens it, and so does a click on its icon next to the clock. Started with Windows or by Smooth, only the
cat comes. The room grows out of the top edge of the bar, always at the same place, and
the cat jumps in. When the room closes, the cat runs out first. By day the sun is in the window, in the evening the lamp
is lit.

The buttons on the wall: breeds (12), toy box, settings, close. A click on the box in the room opens the toys as well.

- **Yarn, toy mouse, dried fish**: drag and throw them.
- **Feather wand, laser**: they follow the pointer. A click or Esc puts them away.
- A click anywhere else in the room calls the cat there.

## With Smooth

Settings, *Add-on of Smooth*, writes `addons\purrch.toml` into the folder of Smooth. After that Smooth lists the cat under
Settings, Add-ons, starts and stops it with the bar, and its islands dip when the cat lands on them. This needs a Smooth
that knows add-ons. With any other the cat still walks on the islands; they just do not dip.

## Command line

`purrch` opens the playroom · `--quiet` only the cat · `--quit` · `--plug` / `--unplug` · `--draw FOLDER` draws every cat, pose and
menu as pictures · `--draw-room FOLDER [fine] [day|night]` draws the room. The pictures in `res` come from `fine`.

Settings are kept in `%LOCALAPPDATA%\Purrch`, or in `PURRCH_HOME`.

## Building

`cargo build --release`. Nothing but the `windows` crate is needed. The cats are drawn by the program itself: round
bones, blended into one body and lit, with fur, whiskers and paw pads (`src/solid.rs`, `src/cat.rs`).
