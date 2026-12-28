# Purrch

A little 3D cat that lives on the taskbar of Windows 11. It sits in a corner, naps, washes itself, walks along the bar
and jumps from island to island. It runs by itself, on the plain taskbar, or as an add-on of Smooth.

## With the cat

| Do | What happens |
| --- | --- |
| Stroke it with the pointer | It purrs, and then shows you what it thinks of you |
| Click it | It answers, in one of many ways. Click too often and it turns its back on you |
| Hold and drag it | It dangles; let go and it lands on its feet, also at the very bottom of the screen. Shake it and it gets dizzy |
| Alt + click it | It curls up on the spot and sleeps until you want something from it: a click, a stroke, a toy |
| Right-click it | A small menu, with the way to its playroom |

It looks at the pointer, sometimes hunts it, and is not in the way: clicks beside it go through.

It walks on top of the bar and its islands, and also down in front of them: it jumps down, and climbs or
leaps up again. In front of the bar every click goes through the cat to what is behind it, and it fades where the pointer is. To
stroke or lift it, wait until it is on top again.

With several screens it lives on the main one and never leaves it, whatever your hand does.

## Visitors

Every few minutes somebody drops by: a mouse to chase, a butterfly (at night a firefly) that may sit on its nose, a bird,
a ladybug, soap bubbles that the pointer can burst too, a ball of yarn or a fish. They never catch a click. Settings,
*Visitors drop by*, turns this off; the menu under the right button invites one at once.

## What it does

It knows 71 acts, from a slow blink to chasing its own tail, and strings them together into little scenes
(`src/skits.rs`). Which one comes depends on where it is, on its mood, on the time of day and on what you do. Every breed has a few that are its
own. In the playroom it scratches the post, eats and drinks, watches birds in the window, digs in the box and boxes the
ball on the tree.

## The playroom

Starting Purrch opens it, and so does a click on its icon next to the clock. Started with Windows or by Smooth, only the
cat comes. The room grows out of the top edge of the bar, always at the same place, and
the cat jumps in. It is as large there as outside. When the room closes it goes at once, and the cat leaps out. By day the sun is in the window, in the evening the lamp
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

`purrch` opens the playroom · `--quiet` only the cat · `--quit` · `--sleep`, `--visit`, `--stroll` ask the running cat for
that · `--plug` / `--unplug` · `--draw FOLDER` draws every cat, pose and
menu as pictures · `--draw-room FOLDER [fine] [day|night]` draws the room. The pictures in `res` come from `fine`.

Settings are kept in `%LOCALAPPDATA%\Purrch`, or in `PURRCH_HOME`.

## Building

`cargo build --release`. Nothing but the `windows` crate is needed. The cats are drawn by the program itself: round
bones, blended into one body and lit, with muzzle, eyelids, hollow ears, toes and paw pads (`src/solid.rs`,
`src/cat.rs`). What they do is in `src/pose.rs`, `src/antics.rs` and `src/life.rs`, who visits
in `src/guests.rs`.
