# Catio

A little 3D cat that lives on the taskbar of Windows 11, and that you look after. It gets hungry and thirsty, thin and fat. It sits in a corner, naps, washes itself, walks along the bar
and jumps from island to island. It runs by itself, on the plain taskbar, or as an add-on of Smooth.

## With the cat

| Do | What happens |
| --- | --- |
| Stroke it with the pointer | It stays as it is, lying, sitting or asleep, and purrs. Then it goes on, or shows you what it thinks of you. After a good while it has had enough. Its belly may be a trap |
| Stroke it from the tail to the head | Its fur stands on end, and has to be put in order again. Rub it very quickly and it crackles |
| Turn the wheel over it | You brush it, until it shines |
| Hold the pointer still at its nose | It sniffs your finger |
| Go round and round it | It turns after you, and gets dizzy |
| Click it | It answers, in one of many ways. Click too often and it turns its back on you |
| Double-click it | A trick: a somersault, a song, a bow |
| Hold and drag it | You have it by the scruff, wherever you took hold of it, and it hangs there level; let go and it lands on its feet, also at the very bottom of the screen. Shake it and it gets dizzy. Hold it gently and it purrs in your hand; throw it up high and it turns over in the air. Fling it about and it gets cross, and in the end it is worn out |
| Alt + click it | It goes to its cushion and falls fast asleep there until you want something from it: a click, a stroke, a toy |
| Right-click it | All about it, on the other side of its card: see below |

It looks at the pointer, sometimes hunts it, and is not in the way: clicks beside it go through.

It walks on top of the bar and its islands, and also down in front of them: it jumps down, and climbs or
leaps up again. In front of the bar every click goes through the cat to what is behind it, and it fades where the pointer is. To
stroke or lift it, wait until it is on top again.

On the bar of Smooth and on the taskbar of Windows it passes behind the icons of the apps, and now and then it dives behind one of them, tail last. Sometimes it looks over an icon and
ducks when the pointer comes near; sometimes it is gone altogether, and only a *meow* may tell you where. Point at its icon and out it
runs. Clicks go to the app as always.

In its corner it has a cushion, soft and low in front, with the print of a paw. When the cat comes near, it comes up on an island of Smooth
or the taskbar of Windows. If Smooth has no island in that corner, one comes up for it, and goes when the cat is away or
when Smooth needs the place. Clicks go through it. Settings, *Cushion in its corner*, turns it off.

After fifty minutes without a break it shows you that it is time to stretch.

With several screens it lives on the main one and never leaves it, whatever your hand does.

## All it can do

The face on its card opens another card above the cat. It shows everything the cat can do, in tabs: point at one to see it, click it and the cat does it at once, toys
and visitors or not. A tab with more than two rows has a bar at its side: pull it, or turn the wheel. The yellow spot marks what it is doing now. The card stays until you close it.

## From a kitten to a cat

Whoever comes to you is a kitten of one month: small, with a large head, short legs and blue eyes. An hour with Catio open is a month of its life. After three of them, at four months, it is half grown and has about half the weight of a cat, and after eleven, when it is a year old, it is as large as it gets (`MONTH`, `HALF` and `GROWN` in `src/clock.rs`). That is as in life.
Until then it grows a little every few minutes, and gets the eyes of its breed. A kitten is hungry sooner, wants to play and to be with you more than
it will later on, and is sooner tired (`own` in `src/mind.rs`). It wears the same clothes, and is as small in the park.
Until it is four months old it jumps no higher than 40 units, where a cat makes 170 (`LEAPS` in `src/clock.rs`): the chest, the beanbag and the first step of a cat tree. It climbs up the bar and the rest of the tree, and the window sill, the shelf, the curtains and the wardrobe have to wait: click there, and it sits below and cries.
It also shows less of what it feels. It is never proud, never sulks, gives no paw, does no tricks and knows no memes, and does something simpler instead (`as_a_kitten` in `src/skits.rs`). In the expressions those have a lock. Its age on the card says which of the three it is, and how long it takes to the next.
While it is in deep sleep, or while you have switched off looking after it, it does not grow. A cat that lived with you before there were kittens is as old as it was.

## Looking after it

A paw stands in the bar, at the left or wherever there is room. It is faint until the pointer comes near. A click on it opens the card of the cat, even when
the cat sits on it, and so does the icon next to the clock. A red dot on it means that the
cat has asked you for something and still waits. Rest the pointer on a button, on the card or on the bar, and a small label says what it is called. It says more only where the name leaves something open.

At first an arrow leads you there: the paw, the fridge, something to eat. Once the cat is old enough for what you cook it leads to the stove, and then it points out four more things on the card, the last of them where to read all about the cat.
It waits while you do something else, can be skipped, and gives up after three starts. *See the guide again* in the settings brings it back (`src/guide.rs`).

The *i* turns the card over, and a right click on the cat shows that side at once: breed, weight and where that is going, its age, how long it has been with you, what it thinks
of you, what it needs, and how full it is, how much it has drunk and how agile it is (the three columns). That side is a cat itself: it has the ears of yours, in its colours, and the pads of a paw fill up the more it likes you.
The icon beside the *i* opens its photos, on a card of their own, six to a page and the last one first. One is taken when it comes, and one with every year of its age, which is every twelve hours with Catio open (`src/diary.rs`). From ten years on the card only says *Grown up*. Click the name there to change it.
A slim row there tells it what to do: go home, nap, deep sleep, or one of its expressions. The same four are the *Actions* on the first side.

- The **fridge** opens on a card. Choose, and the bowl is in your hand: the next click puts it down, and the cat comes.
  If the cat is busy, it finishes what it is about and then comes to eat: the bowl waits for that, for up to five minutes. If it does not want any, it shows you a crossed-out fish at once, even in its sleep. A bowl that nobody waits for is gone after 30 seconds. What the cat has not touched goes back into the fridge, and so does what is still in your hand.
  The fridge holds 10 portions, enough for about five hours. Neither it nor the stove stands on the bar: there is only the card.
- **Cook** at the **stove**. Every food has a little game of its own, about ten seconds long, and all six have one button that says what it does: click it, or press the space bar, at the right moment.
  Kibble: pour while the bag is in the green. Kibble with fish: take the food from the belt and leave the cucumbers. Chicken pâté: cut while the blade is in the green.
  Tuna pâté: hold to pull the lid, and let go in the green. Mackerel: pull at the `!`, never at the `?`. Salmon: press when it leaps into the net, and not when it goes by below.
  Right in the middle counts twice, and the wrong moment costs a second (`src/qte.rs`).
  The first time each of them is easy. Get all of it, and the next time that food is harder: quicker, and with less room for the right moment, up to six times. Get nothing at all, and it is a little easier again (`Craft` in `src/pantry.rs`). Each food
  has goes of its own, from three for kibble to one for salmon. Won or lost, a go is used up, and it comes back after 15 minutes for kibble, 30 for kibble with fish, and one, three, five and eight hours for the others up to salmon. So there is always something to eat, and fish is a treat.
- Point at a food, and beside the card stands how often it is there, when there is one more go, and what a whole portion of it gives, of 100: brown for the stomach, blue against thirst, purple for how agile it gets. The better the food, the more it fills, from 20 for kibble to 50 for salmon. They are the same for every cat. Tins and fish have water in them, dry food makes thirsty, and a bowl of water is 70.
  How soon it is empty again depends on the cat: a sphynx or a kitten is hungry sooner than a Persian, and old cats eat less and drink more (`born` and `aged` in `src/body.rs`).
- An **agile** cat finds coins faster, up to one and a half times. The better the food, the more agile it stays: half of it is gone after almost three hours awake, always more slowly than the stomach empties, so on kibble alone it is hardly agile, and on good food it stays well up. Without it, it finds as many as ever, not fewer.
- A **kitten** finds only milk and porridge there, and neither ever runs out. From 3 months on, two hours after it has come, it eats what is cooked.
  Until then there is nothing at the stove but how long that will take. Then it is unlocked, and an arrow leads you through the first game, which waits until you begin (`src/guide.rs`).
- Kibble you can cook from the beginning. Each of the **other dishes** is bought at the stove with a click, once and for all your cats: three coins for kibble with fish, four for the chicken, five for the tuna and the mackerel, six for the salmon (`DISHES` in `src/clock.rs`).
- **Water** is in the fridge, below the food, and never runs out. It is in your hand at once, and so is the **comb**.
- **Visitor** invites somebody, **go home** calls it to its cushion, and **nap** sends it there to sleep until it has slept enough.
- **Deep sleep** is for when you have to work: it goes to its cushion, too, and never wakes by itself. Meanwhile it gets neither hungry nor thirsty nor lonely, and its catcoins wait until it is up again. Only a bowl on the bar does not wait for it.
- Whatever it eats beyond what it needs makes it fat, and running and hunger make it thin: five shapes, about two stomachs too much for the next one, and twenty minutes of running for the one before. A cat that has enough to eat never gets skinny, however much it plays; only hunger does that.
- Behind that is something nobody is told: how fit the life of the last hours has made it (`fit` in `src/body.rs`), from how agile it was and how much it ran and walked. One lazy afternoon does nothing. But fed on kibble alone, with nobody to play with, a cat gets chubby in about a day with Catio open, without a single portion too many, and stays there. Good food or a toy now and then keeps it just right, and brings it back. Calm breeds, lazy characters and old cats get fat sooner, large, bare and lively ones later, and a kitten needs a lot of it to grow. One that had to starve saves what it can, and gets fatter of its next meals. The numbers are in `src/clock.rs` (`FORGETS` to `GROWS`), and `cargo test weeks_with -- --ignored --nocapture` shows what comes of them.
- Or you choose its figure yourself, from pictures of your own cat in the settings: thin, fit, chubby, round, long, short or tall (`src/figure.rs`). Then it stays like that, whatever it eats and does, and makes no difference to anything but its looks. *Natural* is all of the above.
- The **wardrobe** has 63 things to wear, 23 for the head, 18 for the neck and 22 for the body: from a beanie, a wizard hat, a tomato or a worn assassin's hood on its head, over a scarf, a camera or a string of pearls round its neck, to a hoodie, a yukata, a turtle shell, or the suit of a carrot or a watermelon on its body. The hood and the suit of the carrot belong together: with both on, the leaves are on its head only, and the cat is one whole carrot. And there is weather: a cloud that hangs over its head and rains on it, a suit of clouds, and a tornado that turns round it with leaves in it. That goes on by itself, also while the cat sleeps, and stands still only in the pictures on the cards.
  They are modelled in Blender (`art/hats.py`, `art/necks.py`, `art/coats.py`, `art/garden.py`, `art/sky.py`).
  The bell is a present, and the others cost from 10 coins for a simple one to 30 for a crown or a spacesuit, once and for all your cats. You start with 30. The card shows the head, the neck and the body: click one for everything there is for it, yours or in the shop.
  There are three pages of it, and the wheel turns them as well.
  Click a thing to see it on the cat on the card, and buy it with the button below. Colours cost nothing.
  One in each place, and each in one of nine colours or in one you mix yourself. It keeps them on whatever it does, and they are in its photos (`src/dress.rs`).
- It brings you **catcoins**. After about half an hour it has found three: it comes back with them in its mouth, puts them down near the pointer and waits. Click them, and they are yours. The more it likes you,
  the quicker it finds them, and it looks for none while it starves or sulks. Three piles wait for you at most, and none ever goes away.
  In deep sleep it fetches nothing. What there would have been meanwhile adds up, and after you have woken it, it brings all of that at once, in one pile.
  Every two hours together there are twenty.
  Its birthday is the day it came to you, every year by the calendar and not by its age. What it brings then it does not say.
  Every 20 minutes there is one more thing to win at the stove, worth two: for a game that you finish. The card shows how many you have (`src/purse.rs`).
- The coin on that card opens the **shop**, and so does the button beside the playroom. At the left is what there is to look for, for the cat and for the room; click a thing and you see it at the right, on the cat or in a picture of your room as it is now. With something for the cat on, the cat goes round, so that you see it from all sides; pull it, and it goes with your hand and stays that way. If the room is open, it stands there meanwhile as well.
  *Buy* puts it there for good. What is yours already is in the shop as well, to change back to it (`src/shop.rs`).
- It only lives while Catio runs. Quit, and it all stands still until the next time.
- You do not want to look after it? Settings, *Look after the cat*, turns all of this off. Then it does not grow, gets neither hungry nor thirsty, fat nor thin, and its affection stays as it is.
  There is no food, no comb, no clothes and no coins, and it still walks about, sleeps and plays. Turn it on again and all is as you left it: its age, its needs, your coins, your clothes and what is in the fridge.

All the numbers are in `src/clock.rs`, but for the prices, which are with the things (`src/dress.rs`, `src/decor.rs`), and how hard the little games are (`src/qte.rs`).
What comes of them in whole days, for somebody clumsy, somebody ordinary and somebody who never misses anything, tells `cargo test days_with -- --ignored --nocapture` (`src/life/days.rs`).

## The park

**Hidden for now.** Nothing in Catio leads to it, and Catio does not connect to it. `OPEN` in `src/park.rs` brings it back, as it is described here.

*The park*, on the card of the cat, opens a window onto a bar like yours, with a tree to scratch and to climb, water, a plant, yarn, a box, flowers with a butterfly and a cushion. There is only one park, for everybody who has
Catio, and everybody sees the same in it. **Let my cat in**, and it leaves your bar and is there, among nine others at most. They sniff at each other, rub heads, box, race, dance, sleep side by side, or bristle and
hiss until one of them runs. Who gets on with whom depends on their characters, and lasts.

You only look on: nobody can stroke, feed or lift a cat there, neither yours nor another one, and while yours is out the paw in your bar opens the park instead of its card. **Call it home** and it comes back, as hungry as it left.
It also comes back when Catio cannot reach the park for a minute and a half.

- The others see its name, its breed, what it wears, how fat and shaggy it is, and its character. Nothing else leaves your computer, and nothing at all unless you open the park.
- The park is a list of ten places on the server of CandyPot, a Firebase Realtime Database (`park/cats`, with its rules in `database.rules.json` there). Catio signs in without a name, and keeps what it is known by again in `park.txt`.
- The server knows only who is there, not what they do. Every Catio works that out for itself from the list and the time of the server, and so all see the same (`src/park/play.rs`). Every half a minute each cat says that it is still there;
  after 90 seconds without a word its place is free.
- To try it without the real server: `node tools/park-server.mjs RULES.json --bots 9`, and start Catio with `CATIO_PARK=http://127.0.0.1:9123`. With `--check` it only tries out the rules.

## Signs

It does not speak. It cries, or a picture stands over its head, but never both in one bubble: a fish when it is hungry, a drop of water when it is thirsty, a heart when it likes something. With a green tick the fish means that it has had enough to eat, and the drop that it is no longer thirsty; crossed out, that it is full and does not take any. As long as it is hungry or thirsty, its cries and that one picture take turns. It has a good many noises: meow and mew, a purr, a growl, a hiss, a sneeze, a hiccup, a yawn. Which food it would like it never says. All of that is to be seen, not to be heard: Catio makes no sound.

## Toys

*Toys*, on the card of the cat, opens a card just like that. Take one out
and the card makes room for the game; click it there again and it goes back. It works the same with and without the playroom.

A minute after it came out, or after you let go of it, a toy goes back by itself. The feather wand and the laser go after 15 seconds already when you do not play with them.
One click on a toy puts it away at once, like the comb.

- **Yarn, dried fish**: drag and throw them.
- **Toy mouse**: throw it, too. It has a spring and no sense: it dashes, zigzags, whirls, hops and jams, and dodges when the cat comes.
  Most swipes miss, and when the cat has it, it soon slips out between its paws. After half a minute the spring runs down.
  Pick it up and it is wound again.
- **Feather wand, laser**: they follow the pointer. A click anywhere or the right button ends that, and in the playroom Esc as well.
- **Cucumber**: it lies behind the cat all of a sudden. Wait until it turns round. After a few leaps it finds out that this is
  only a vegetable. Drag it near and it begins again.

## Breeds and coats

There are 16 breeds to choose from, and each comes in the coats that are usual for it: 81 cats in all (`src/breed.rs`). One more is hidden. Breed and coat are chosen
separately, in the settings:
the first page has the breeds, all in the same grey, and a click on one leads to a second page with its coats. Both show the cat as it
will be when it is grown up. A coat leads to the cat itself: it stands on a turntable, and you can pull it round to see it from all sides
(the wheel and the keys do that too). Only the button there makes it yours. Of your first cat you also choose there whether to raise it from a
kitten, which it is unless you say otherwise, or to have it grown up. After that you can change breed and coat as often as you like: it stays the
same cat, with its age, its photographs, its affection, your coins and its clothes. While its card is open the cat stays where it is: it
sits, looks, washes or yawns, but goes nowhere.

The hidden one is the *Bunny Cat*. It is in the list once its code has been entered in the settings, at *Gift code* (`src/gift.rs`), and stays there. Whoever had one before it was hidden keeps it.
It is a cat that looks like a rabbit: long ears, large hind feet, a white scut. It eats and lives like all the others, but it does not meow: it honks, squeaks and sniffs, and clicks its teeth when it is happy (`said` in `src/words.rs`). It moves in its own way, too (`src/hare.rs`).
It does not walk, it hops: in small steps, in happy hops, in high ones, and in long bounds when it is in a hurry, and it always comes down where it wants to be.
When it is glad it leaps up and twists in the air, when something alarms it, it thumps with its hind feet so that the bar shakes, and it pulls its ears down one by one to comb them.
As with every kitten, the leap and the thumping come only at four months. Its ears lie on its back when it runs, sneaks or sleeps.

## Visitors

Every few minutes somebody drops by: a mouse to chase, a butterfly (at night a firefly) that may sit on its nose, a bird,
a ladybug, soap bubbles that the pointer can burst too, a ball of yarn or a fish. They never catch a click. *Visitor* on the card
of the cat invites one at once.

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
own, and so have some coats of the house cat. In the playroom it scratches the post, watches birds in the window, digs in the toy box and boxes the
ball on the tree.

A fright shows on all of it: its back becomes a bow, the hair stands up along its spine, its tail turns into a bottle brush, and it bares its fangs. The hair is up at once and lies down slowly,
unless the cat shakes itself. A cat without hair can only arch its back.

Now and then a glass of water or a plant in its pot stands on the bar. The cat looks at you and pushes it, a little
further each time, until it breaks: right there, or over the front of the bar. A click on the cat in time saves it.
*Knocks it over* in the expressions asks for one at once.

Sixteen of them are famous cats of the internet: the one that spins, the one whose mouth goes pop, the crying one, *Huh?*, the
one that is happy, the one that nods to the music, the grumpy one, the one that is yelled at, the side eye, the polite smile,
the shocked one, the one with the bongos, the one that drools, the one that coughs, the one that
has seen the light and the one that is still loading. They have a tab of their own in the expressions, and now and then the cat plays one by itself.

It is on all fours or sits nearly all the time. On its hind legs it stands of its own accord only now and then (`UPRIGHT` in
`src/skits.rs`), at a post, or at a toy that hangs high; and of course when you ask for it.

## What you do to it

It answers to what has just happened, and to how bad that was (`src/temper.rs`). It is the same for every cat, and teasing never costs you its affection:

- **Thrown**: it turns round in the air, comes down on its front paws, then on all four, and slides on. Only a cat whose head spins because you shook it,
  or that is slammed against the ground or the side of the screen, ends up on its back and sees stars. Put down gently it does not mind. Thrown, it shakes itself the first time and looks at you askance, the next time it hisses, then it strikes at you, runs off and turns its back on you.
- **Cross**: flat ears, narrow eyes, a tail that lashes. It hisses when you click it, strikes at a hand that strokes it, struggles when you pick it up and
  does not care for toys. It is quickly cross and slowly glad again: nothing pleases it for the first 45 seconds, and then it comes up one step at a time, however kind you are.
- **Worn out**, from being thrown or from running after things for too long: it pants with its tongue out, drops where it is, does not run or play, and sleeps
  until it is rested.

## Its day

It lives like a real cat, only three times as fast, and it sleeps less than one, so that you have more of it. Hungry and thirsty it gets sooner still: about two hours after a full meal there is nothing left (`src/clock.rs`; the numbers are measured in `src/life/days.rs`):

| | A real cat | Here |
|---|---|---|
| Awake at a time | about 50 minutes | about 25 |
| Asleep at a time | a good hour | about 14 |
| Asleep in all | 12 to 16 hours of 24 | a bit more than a third of the time |
| Hungry once it was full | about 8 hours | a good hour |
| Thirsty again | 5 to 6 hours | a good hour |

- **Sleepy**: it yawns, nods, its lids droop, it goes home and wants no games any more. A few minutes later it sleeps, sooner after a meal. What hour of the day it is makes no difference.
- **Asleep**: it turns over now and then, dreams with twitching paws, and shows you its belly if it trusts you. Rested it gets up by itself, stretches, washes, and looks for something to do. A click, a stroke or a toy that it
  likes wakes it at any time, and if it is still sleepy it soon goes back to bed. Hunger and thirst wake it too, once the deepest sleep is over.
- **Called away**: click it, stroke it, pick it up or show it a toy while it is on its way to its bowl or to its coins, and it does that first. Then it goes on with what it was about, and it is the same
  with a wash, a game of its own, a walk or what it was asking you for. Only when it has to go out it does not stop for a toy (`puts_off` in `src/life.rs`).
- **Hungry or thirsty**: it asks you, and in between it goes to where the bowl always stands, sniffs, and looks at you.
- **After a meal**: every second or third time it runs off the screen on the left a few minutes later to relieve itself, and is back within half a minute. Meanwhile a small bubble in that corner tells you what it is doing. There is nothing for you to clean up.
- A kitten is hungry sooner and sleeps more, and so does a lazy cat. Its card says when it is sleepy or asleep, and a moon on it shows how sleepy, from 50 of 100 on. Asleep it wanes.

## A mind of its own

Every cat is born different: more or less lazy, playful, fond of company and curious. It gets sleepy, restless and lonely as time goes by, and that
decides what it does next, together with hunger and thirst (`src/will.rs`). It eats only when it has room for it. How full it is, how much it has drunk and how agile it is stands on its card, the rest you see by watching it. And it learns (`src/mind.rs`):

- What it did in the last few seconds before you stroke, brush or cuddle it, it does more often from then on, up to three times as often. What it did before
  you shook it, ruffled its fur or clicked it to distraction, it does less often.
- It is fond of you, from 0 to 100, and the higher the slower that grows (`src/bond.rs`). A cat that trusts you can be stroked for longer. The same kindness counts once in 20 minutes, and only an empty
  stomach takes any of it away.
- Catch it with its paw on the glass, again and again, and it knocks things over less often.
- When it misses you it comes along the bar to where your pointer is and asks for you, at most every few minutes. It learns at which hours of the day you
  have time for it, and waits for you then.

### What it gets tired of

Nothing stays new for it (`src/whims.rs`, `src/life/whim.rs`). None of this is shown as a number; you see it in what it does.

- **Toys** wear off while it plays: first it goes all out, then it walks instead of running and watches lying down, and in the end it turns away. About four throws of the same toy in a row
  are enough. Then it may show you a picture of the toy that it would rather have. Another toy is fun at once, and the old one is again after a quarter of an hour or more. The same one every
  day wears off for good, slowly, and too much of all of them is too much as well. Every cat has its favourites, and a good game makes it like that toy more. A light that it never catches annoys it.
- **Food**: the same dish every time it leaves standing, as long as it is not really hungry.
- **Cucumbers**: after three or four it knows that it is only a vegetable. After an hour or two it has forgotten that. Visitors that come all the time are less exciting, too.
- **Hours**: it learns when there is something to eat, and waits where the bowl always stands.
- **Your hand**: throw it or shake it, and for a while it shies away from a quick pointer. Come slowly, stroke it or feed it, and it forgets sooner. It prefers the places where it was well off.
- **Asking**: if asking helps, it asks more often. If you do not answer when it wants to play, it waits longer every time. Ignored, it may push something over.

All of that happens on your computer, with nothing but a few numbers in `mind.txt` and `care.txt` next to the settings. `catio --mind` tells you what is in there. Quit Catio and
delete both files, and a new kitten comes to you. Another breed or coat is the same cat in another dress.

## Settings

The gear on the card of the cat, or beside the playroom: another cat, its corner, its figure, the language (Vietnamese unless you choose English), what it may do, and a place for a gift code. Every change shows at once, and the card stays until you close it.
The first start also makes Catio start with Windows; the switch for that is here.

Start Catio by hand and the card of the cat opens. Started with Windows or by Smooth, only the cat comes.

### Gift codes

A code opens the hidden breed or brings coins. Which codes there are, and what each one brings, is not in the program but in a project at Supabase, so a new code works at once for everybody who has a version
that asks there (`src/gift.rs`). Catio sends the code and a random number that stands for this computer (`gift.txt`), nothing else, and only when you hand one in. Coins from a code are presents, and every code brings its coins to a purse once.

To set it up, run `supabase/gift.sql` in the SQL editor of the project, and put its address and its *publishable* key into `SERVER` and `KEY` in `src/gift.rs`. The secret key belongs nowhere in here. It is the project of
QuestLog at the moment; the codes have a schema of their own there, `gift`. New codes are made on
a small page of its own, which also shows how they are doing and turns them on and off. The page asks for a password. That is set in the SQL editor with `select gift.lock('...');`, only its bcrypt sum is kept, and whoever
was in has to come in again. Ten wrong ones within an hour from one address, and it has to wait.

The SQL editor can do all of it, too:

```sql
-- 50 coins for the first 100 computers, until the end of January in Vietnam. It answers with a code that nobody can guess.
select gift.make('coins', 50, uses => 100, ends => '2027-02-01 00:00+07');
-- The hidden breed, for everybody and for ever, with a code of your own: 4 to 16 letters and digits.
select gift.make('bunny', code => 'YOUR CODE');
-- How they are doing, and one that is over.
select code, kind, coins, used, uses, ends, active from gift.codes order by id;
update gift.codes set active = false where code = 'YOURCODE';
```

Twenty wrong codes within an hour from one address, and it has to wait. Short codes can still be guessed in the long run; those that bring much had better be made up by `gift.make`. `.github/workflows/gifts.yml` asks the project something
a few times a day, because Supabase pauses free ones that nobody uses. `node tools/gifts.mjs` is such a server on your own computer, page and all, to try things with.

### New versions

Catio asks GitHub for the newest release when it starts and every three hours, and after ten minutes if nobody answered. If there is one, the icon beside the clock says so once, and the settings and the paw
as long as it is not here. Nothing is installed by itself: *Update* in the settings fetches it, compares its SHA-256 with the one GitHub names, tries whether it starts, and puts it in place of the old one. The old one
watches the new one for twenty seconds and takes its place again if it does not start (`src/update.rs`). As an add-on of Smooth there is no icon, only the settings and the paw.

A release is found if it is the latest one of `danhtran172/Catio`, its tag is the version in `Cargo.toml` with a `v` in front, and it has a file `catio.exe`:
`gh release create v0.2.0 target/release/catio.exe`. As long as the repository is private, only computers where `gh` has signed in see it.

## The playroom

It never opens by itself, only with *Room* on the card of the cat, which also puts it away again. At the very first start you choose a cat on a card in the middle of the screen; until then there is none. The line at the top of the card folds it into the paw, a click there brings it back, and the cross ends Catio. Neither of them chooses a cat: the next start asks again. The room grows out of the top edge of the bar, always at the same place, and
the cat jumps in. It is as large there as outside. When the room closes it goes at once, and the cat leaps out. By day the sun is in the window, in the evening the lamp
is lit.

The whole room is there to be used. The cat sits on the window sill, on the shelf and on the wardrobe, climbs the curtain to its rod, scratches the tree, and hides
among the toys. The beach ball rolls, and the roly-poly doll always gets up again (`src/props.rs`).

- The **wardrobe**: click it, and its doors open together with the card of the clothes. A click on the box of toys opens the toys.
- **Decorate**, the palette: nothing is chosen at first. Click a thing in the room, or its picture on the card, and the card shows how else it can look. A second click lets go of it. Wall, floor, curtain, rug, wardrobe, tree, picture, shelf
  and corner come in seven or eight styles each, in one of nine colours or in one you mix yourself. Three or four of them are there from the beginning. The other four cost from 10 to 30 coins: a click on one leads to the shop.
  All but the wall, the floor and the wardrobe can also be put away. The cushion on the taskbar is on the card, too, and takes a colour like the rest.
  What is put away the cat cannot sit on. Arrow left and right go from thing to thing, up and down through the styles, Esc goes back to all of them and then ends it. It is all kept in `room.txt` (`src/decor.rs`).
- The room has a **day of its own**: a whole one goes by in every hour of your clock. It is midnight in there at the full hour, light from a quarter past to a quarter to, and noon at half past.
  Only the light, the window and the clock on its wall go by that. The cat, its hours and everything else keep to the real time (`indoors` in `src/sys.rs`).
- The buttons stand in a column at the right of the room: settings, decorate, shop, close.
- **Everything in the room does something** when you click it, nearly every style in its own way: the fish swims a round, the castle lets off fireworks, the lamp and the candles go on and off, the blind goes up, the moon grows,
  the clock tells the time of the room, and the radio and the gramophone play a song until you click them again (`src/trick.rs`, `src/tune.rs`). The cat comes to see it, up to the sill, the shelf, the wardrobe and the curtain rod as well. You can also carry the cat and put it down up there.

## With Smooth

Any Smooth will do, as it is: the cat lives on its islands as it does on the taskbar, whether the bar is open or not.

A Smooth that knows add-ons can start and stop the cat itself: `catio --plug` writes `addons\catio.toml` into its folder.
Its islands also dip when the cat lands on them.

## Command line

`catio` opens the card of the cat, `--settings` its settings · `--quiet` only the cat · `--quit` · `--sleep`, `--visit`, `--stroll`, `--faces`, `--toys`, `--hide` ask the running
cat for that · `--mind` what it is like and what it has learned · `--plug` / `--unplug` · `--draw FOLDER` draws every cat, pose and
menu as pictures, and with `worn` after it everything it can wear · `--draw-room FOLDER [fine] [NAME ...]` draws the pieces of the room, all or only those. The pictures in `res/room` come from `fine`.
The cushion is made with Blender: `blender -b --factory-startup -P art/bed.py -- res/bed.png 6 128`.
So is what it wears, with `-P art/wear.py -- res/wear`, and what the little games, the bowls and the fridge show, with `-P art/game.py`. After either, names draw only those.
The things for the room that the shop sells are modelled in `art/house.py`: `-P art/room.py -- res/room tree-castle`. `catio --draw FOLDER tricks [NAME ...]` shows what each thing does, moment by moment.

Settings are kept in `%LOCALAPPDATA%\Catio`, or in `CATIO_HOME`.

Until the end of 2026 it was called Purrch. The two have nothing to do with each other any more: Catio neither reads nor changes anything of a Purrch that was there before, and starts with a new kitten. To have only one cat on the bar, quit Purrch and switch off that it starts with Windows.

## Building

`cargo build --release`. Nothing but the `windows` crate is needed. The cats are drawn by the program itself: round
bones, blended into one body and lit, with muzzle, eyelids, hollow ears, toes and paw pads (`src/solid.rs`,
`src/cat.rs`). What they do is in `src/pose.rs`, `src/antics.rs`, `src/hare.rs` and `src/life.rs`, how it feels in `src/temper.rs`, what it needs in `src/body.rs` and `src/life/care.rs`, the kitchen in `src/kitchen.rs`, `src/card.rs`, `src/qte.rs` and `src/arcade.rs`, what it learns in `src/mind.rs`, who visits
in `src/guests.rs`, the card with all of it in `src/faces.rs`.
