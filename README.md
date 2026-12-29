# Purrch

A little 3D cat that lives on the taskbar of Windows 11. It sits in a corner, naps, washes itself, walks along the bar
and jumps from island to island. It runs by itself, on the plain taskbar, or as an add-on of Smooth.

## With the cat

| Do | What happens |
| --- | --- |
| Stroke it with the pointer | It purrs, and then shows you what it thinks of you. After a good while it has had enough. Its belly may be a trap |
| Stroke it from the tail to the head | Its fur stands on end, and has to be put in order again. Rub it very quickly and it crackles |
| Turn the wheel over it | You brush it, until it shines |
| Hold the pointer still at its nose | It sniffs your finger |
| Go round and round it | It turns after you, and gets dizzy |
| Click it | It answers, in one of many ways. Click too often and it turns its back on you |
| Double-click it | A trick: a somersault, a song, a bow |
| Hold and drag it | It dangles; let go and it lands on its feet, also at the very bottom of the screen. Shake it and it gets dizzy. Hold it gently and it purrs in your hand; throw it up high and it turns over in the air. Fling it about and it gets cross, and in the end it is worn out |
| Alt + click it | It curls up on the spot and sleeps until you want something from it: a click, a stroke, a toy |
| Right-click it | A small menu, with the way to its playroom, to all it can do and to the settings |

It looks at the pointer, sometimes hunts it, and is not in the way: clicks beside it go through.

It walks on top of the bar and its islands, and also down in front of them: it jumps down, and climbs or
leaps up again. In front of the bar every click goes through the cat to what is behind it, and it fades where the pointer is. To
stroke or lift it, wait until it is on top again.

On the bar of Smooth and on the taskbar of Windows it passes behind the icons of the apps, and now and then it dives behind one of them, tail last. Sometimes it looks over an icon and
ducks when the pointer comes near; sometimes it is gone altogether, and only a *meow* may tell you where. Point at its icon and out it
runs. Clicks go to the app as always. Settings, *Hides behind app icons*, turns it off; then it walks in front of them.

In its corner it has a cushion. When the cat comes near, the edge of the bar sags there and the cushion lies in it: in an island of Smooth
or the taskbar of Windows. If Smooth has no island in that corner, one comes up for it, and goes when the cat is away or
when Smooth needs the place. Clicks go through it. Settings, *Cushion in its corner*, turns it off.

After fifty minutes without a break it shows you that it is time to stretch.

With several screens it lives on the main one and never leaves it, whatever your hand does.

## All it can do

*Expressions*, in the menu under the right button or with the face on the wall of the playroom, opens a card above the room, or above
the cat while there is no room. It shows everything the cat can do, in tabs: point at one to see it, click it and the cat does it at once, toys
and visitors or not. The yellow spot marks what it is doing now. The card stays until you close it.

## Words

What it does stands over its head, in English or in Vietnamese as chosen in the settings, and every few minutes it says meow just so. It makes no sound.

## Toys

*Toy box*, in the same menu, with the chest on the wall of the playroom or with the one on its floor, opens a card just like that. Take one out
and the card makes room for the game; click it there again and it goes back. It works the same with and without the playroom.

A minute after it came out, or after you let go of it, a toy goes back by itself.

- **Yarn, dried fish**: drag and throw them.
- **Toy mouse**: throw it, too. It has a spring and no sense: it dashes, zigzags, whirls, hops and jams, and dodges when the cat comes.
  Most swipes miss, and when the cat has it, it soon slips out between its paws. After half a minute the spring runs down.
  Pick it up and it is wound again.
- **Feather wand, laser**: they follow the pointer. *Put away* in the menu ends that, and in the playroom a click or Esc.
- **Cucumber**: it lies behind the cat all of a sudden. Wait until it turns round. After a few leaps it finds out that this is
  only a vegetable. Drag it near and it begins again.

## Breeds and coats

There are 16 breeds, and each comes in the coats that are usual for it: 81 cats in all (`src/breed.rs`). Breed and coat are chosen
separately. In the menu under the right button the arrows change the breed and the drops below it the coat. In the playroom
the first page has the breeds, all in the same grey, and a click on one leads to a second page with its coats. While the menu is open the cat stays where it is: it
sits, looks, washes or yawns, but goes nowhere.

## Visitors

Every few minutes somebody drops by: a mouse to chase, a butterfly (at night a firefly) that may sit on its nose, a bird,
a ladybug, soap bubbles that the pointer can burst too, a ball of yarn or a fish. They never catch a click. Settings,
*Visitors drop by*, turns this off; the menu under the right button invites one at once.

The cat does not always do the same about them. Each one can go three ways, and never the same way twice in a row (`Kind::manners` in `src/guests.rs`):

| Visitor | It hunts | Or | Or |
| --- | --- | --- | --- |
| Mouse | Chases it, and it slips out between its paws | Is afraid of it: jumps back, bristles, hisses | Makes friends, nose to nose |
| Butterfly | Leaps at it | Watches spellbound, and lets it sit on its nose | Turns after it until it falls over |
| Firefly | Leaps at it | Lies down and gets drowsy in its light | Dances with it |
| Bird | Stalks it | Stays where it is and chatters at it | Sings along |
| Ladybug | Sniffs at it, and then swipes | Backs away from it, step by step | Puts its chin down, and up it climbs, onto its head |
| Soap bubbles | Boxes them | Jumps whenever one bursts | Lets them burst on its nose, and sneezes |

Which one comes depends on its character, on its mood and on how much it feels like playing.

## What it does

It knows 104 acts, from a slow blink to chasing its own tail, and strings them together into little scenes
(`src/skits.rs`). Every minute or so it washes, and it plays by itself: it stalks something that only it can see, goes
round in circles, claps at a fly, bats at its tail or races and skids. Which one comes depends on where it is, on its mood, on the time of day and on what you do. Every breed has a few that are its
own, and so have some coats of the house cat. In the playroom it scratches the post, eats and drinks, watches birds in the window, digs in the toy box and boxes the
ball on the tree. It also makes a mess: see below.

A fright shows on all of it: its back becomes a bow, the hair stands up along its spine, its tail turns into a bottle brush, and it bares its fangs. The hair is up at once and lies down slowly,
unless the cat shakes itself. A cat without hair can only arch its back.

Now and then a glass of water or a plant in its pot stands on the bar. The cat looks at you and pushes it, a little
further each time, until it breaks: right there, or over the front of the bar. A click on the cat in time saves it.
*Knocks it over* in the expressions asks for one at once, and it goes together with *Visitors drop by*.

Sixteen of them are famous cats of the internet: the one that spins, the one whose mouth goes pop, the crying one, *Huh?*, the
one that is happy, the one that nods to the music, the grumpy one, the one that is yelled at, the side eye, the polite smile,
the shocked one, the one with the bongos, the one that drools, the one that coughs, the one that has seen the light and the one that is
still loading. They have two tabs of their own in the expressions, and now and then the cat plays one by itself.

It is on all fours or sits nearly all the time. On its hind legs it stands of its own accord only now and then (`UPRIGHT` in
`src/skits.rs`), at a post, or at a toy that hangs high; and of course when you ask for it.

## What you do to it

It answers to what has just happened, and to how bad that was (`src/temper.rs`). Nothing of this is kept, and it is the same for every cat:

- **Thrown**: it turns round in the air, comes down on its front paws, then on all four, and slides on. Only a cat whose head spins because you shook it,
  or that is slammed against the ground or the side of the screen, ends up on its back and sees stars. Put down gently it does not mind. Thrown, it shakes itself the first time and looks at you askance, the next time it hisses, then it strikes at you, runs off and turns its back on you.
- **Cross**: flat ears, narrow eyes, a tail that lashes. It hisses when you click it, strikes at a hand that strokes it, struggles when you pick it up and
  does not care for toys. Half of that is gone after 35 seconds. Hold it still, or stroke it once it lets you, and it is over sooner.
- **Worn out**, from being thrown or from running after things for too long: it pants with its tongue out, drops where it is, does not run or play, and sleeps
  until it is rested.

## A mind of its own

Every cat is born different: more or less lazy, playful, fond of company and curious. It gets sleepy, restless and lonely as time goes by, and that
decides what it does next. And it learns (`src/mind.rs`):

- What it did in the last few seconds before you stroke, brush or cuddle it, it does more often from then on, up to three times as often. What it did before
  you shook it, ruffled its fur or clicked it to distraction, it does less often.
- It trusts you more or less. A cat that trusts you can be stroked for longer. One that does not has enough of it sooner, and forgives you within hours.
- Catch it with its paw on the glass, again and again, and it knocks things over less often.
- When it misses you it comes along the bar to where your pointer is and asks for you, at most every few minutes. It learns at which hours of the day you
  have time for it, and waits for you then.

All of that happens on your computer, with nothing but a few numbers in `mind.txt` next to the settings. `purrch --mind` tells you what is in there. Quit Purrch and
delete the file, and a new cat is born. Another breed or coat is the same cat in another dress.

## The playroom

The first start also makes Purrch start with Windows; the switch for that is in its settings.

Starting Purrch opens it, and so does a click on its icon next to the clock. Started with Windows or by Smooth, only the
cat comes. The room grows out of the top edge of the bar, always at the same place, and
the cat jumps in. It is as large there as outside. When the room closes it goes at once, and the cat leaps out. By day the sun is in the window, in the evening the lamp
is lit.

The whole room is there to be used. The cat sits on the window sill and on the shelf, climbs the curtain to its rod, and hides in the
cardboard box and among the toys. Most things come loose: books, the lamp, the cactus, the hanging plant, the picture, the
plant in the corner, the wooden blocks, the bowl. A paw pushes them off, they fall, bounce, roll and lie about. Clay and glass
break: pots, the lamp, the picture frame and, after a few knocks, the bowl burst into pieces that fly, lie there and can be kicked. The plants
lie among them with their roots in soil. The beach ball rolls, and the roly-poly doll always gets up again. If the lamp falls at night the room
goes dark. A toy that you throw knocks things over, too. Close the room and everything is back in its place the next time (`src/props.rs`).

The buttons on the wall: expressions, breeds and their coats, toy box, settings, close. A click on the box in the room opens the toys as well.

- A click anywhere else in the room calls the cat there: also up to the sill, the shelf and the curtain rod. Click a thing and the cat goes and
  does something about it. You can also carry the cat and put it down up there.

## With Smooth

Any Smooth will do, as it is. Settings, *Follow Smooth*: the cat comes when the bar opens and goes when it closes. Without
the cat Purrch only looks once a second whether there is a Smooth; it starts with Windows for that. Open the playroom
while there is no Smooth and the cat stays until one has come and gone.

A Smooth that knows add-ons can start and stop the cat itself: `purrch --plug` writes `addons\purrch.toml` into its folder.
Its islands also dip when the cat lands on them.

## Command line

`purrch` opens the playroom · `--quiet` only the cat · `--quit` · `--sleep`, `--visit`, `--stroll`, `--faces`, `--toys`, `--hide` ask the running
cat for that · `--mind` what it is like and what it has learned · `--plug` / `--unplug` · `--draw FOLDER` draws every cat, pose and
menu as pictures · `--draw-room FOLDER [fine] [day|night]` draws the room. The pictures in `res` come from `fine`.

Settings are kept in `%LOCALAPPDATA%\Purrch`, or in `PURRCH_HOME`.

## Building

`cargo build --release`. Nothing but the `windows` crate is needed. The cats are drawn by the program itself: round
bones, blended into one body and lit, with muzzle, eyelids, hollow ears, toes and paw pads (`src/solid.rs`,
`src/cat.rs`). What they do is in `src/pose.rs`, `src/antics.rs` and `src/life.rs`, how it feels in `src/temper.rs`, what it learns in `src/mind.rs`, who visits
in `src/guests.rs`, the card with all of it in `src/faces.rs`.
