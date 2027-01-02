//! How fast it all goes. Every number of the care for the cat is here, so that you can turn them.
//! A cat of this kind ages many times faster than a real one, and only while the program runs. Its days are another matter: it gets
//! sleepy like a real cat, only three times as fast. But it sleeps a third less than one, so that there is more of it to see, and at any hour of the day alike.
//! Hungry and thirsty it gets sooner still, so that there is something to do for it: after two hours there is nothing left of either.

pub const MINUTE: f32 = 60.0;
pub const HOUR: f32 = 3600.0;

// Its age. All of these count only while the program runs.

/// An hour with you is a month for it, however old it is.
pub const MONTH: f64 = 3600.0;
/// It comes to you that many months old, a kitten. From `HALF` on it is no kitten any more and no cat yet, which is after three hours,
/// and with `GROWN` it is as large as it gets, after eleven. That is as in life.
pub const BORN: f64 = 1.0;
pub const HALF: f64 = 4.0;
pub const GROWN: f64 = 12.0;
/// So high a kitten jumps, and a cat, in units of the interface. Where a kitten cannot jump it climbs, if there is something to hold on to.
/// The first step of a cat tree, the chest and the beanbag are below that. The bar, the window sill and the wardrobe are not.
pub const LEAPS: (f32, f32) = (40.0, 170.0);
/// One that was grown up when it came is that old.
pub const ADULT: f64 = 12.0;
/// From this many months on nobody counts any more.
pub const RIPE: u32 = 120;
/// Fatter or thinner is in comparison with what it was about so long ago.
pub const SLOWLY: f32 = 40.0 * MINUTE;

// What goes on inside it.

/// So much faster than in life.
pub const FAST: f32 = 3.0;
/// From full to an empty stomach, awake. Asleep it takes twice as long, and with that about two hours go by for a grown cat. It asks for a meal
/// after a good one.
pub const EMPTIES: f32 = 105.0 * MINUTE;
/// The same for water.
pub const DRIES: f32 = 105.0 * MINUTE;
/// Awake for so long it is dead tired, and asleep for so long it has slept enough. It goes to bed before it is that tired, so it is awake for about
/// 25 minutes, and sleeps for about 14: a bit more than a third of the time, and a kitten two fifths. In life it would be more than half.
/// Whoever turns these has to look at everything below that goes by how long it is up: hunger, thirst, `STIFFENS`, and what running and walking do.
pub const TIRES: f32 = 135.0 * MINUTE / FAST;
pub const SLEEPS: f32 = 54.0 * MINUTE / FAST;
/// Half of how agile it is is gone after that time, awake: that goes down more slowly than the stomach empties, always. So every food has its own height at which it stays, and only the best of it comes near the top.
pub const STIFFENS: f32 = 2.7 * HOUR;
/// From neat to shaggy. Long hair is quicker.
pub const SHAGS: f32 = 4.0 * HOUR;
pub const LONG_HAIR: f32 = 1.6;
/// An ordinary portion fills so much of the stomach.
pub const PORTION: f32 = 0.3;
/// From so many months on it eats what grown cats eat, two hours after a kitten has come. Until then there is only milk and porridge for it.
pub const WEANED: f64 = 3.0;
/// What a whole portion of each food gives, from kibble to salmon and then milk and porridge, in points of 100: for the stomach, and against thirst. It is the same for every cat.
/// The better the food, the more it fills: a fifth of the stomach for kibble, and half of it for salmon.
/// As in life there is a lot of water in what comes out of a tin, some in fish, and dry food takes more than it brings.
pub const FILLS: [i32; 8] = [20, 25, 30, 35, 40, 50, 25, 35];
pub const WETS: [i32; 8] = [-3, -2, 10, 10, 7, 8, 15, 8];
/// And how agile it gets: the better the food, the more so. It finds coins the faster.
pub const AGILE: [i32; 8] = [1, 2, 4, 9, 15, 22, 1, 2];
/// The same for a whole bowl of water.
pub const WATER: i32 = 70;
/// Above full it is digested that fast: half of it is gone after so long. All of that becomes fat.
pub const SETTLES: f32 = 13.0 * MINUTE;

/// It has to go once so much of a stomach has gone through it, and a whole one takes that long: a few minutes after every second or third meal.
/// In life that takes the better part of a day, but nobody would ever see it then.
pub const HEAVY: f32 = 0.8;
pub const PASSES: f32 = 8.0 * MINUTE;
/// How long it is outside for that, from and to.
pub const BUSY: (f32, f32) = (20.0, 30.0);

// Its weight. A shape is one step: skinny, thin, just right, chubby, a ball.

/// So many portions too many are one shape more. It lives on some of that meanwhile, so it takes more.
pub const SHAPE: f32 = 4.4;
/// What it lives on makes it fat, or thin, by how long it lives and not by how much goes through it: in this time as much as one stomach too many.
pub const LIVES: f32 = 4.5 * HOUR;
/// One shape less after so long of running, of walking, and of an empty stomach.
pub const RUNS_OFF: f32 = 52.0 * MINUTE;
pub const WALKS_OFF: f32 = 10.0 * HOUR;
pub const STARVES: f32 = 3.5 * HOUR;
/// How fit it is goes by the life it leads: half of what it was is forgotten after so long. One lazy afternoon does nothing, many of them do.
pub const FORGETS: f32 = 6.0 * HOUR;
/// What counts for it: how agile it is, and the time it runs and walks. An ordinary cat that somebody plays with now and then comes to `USUAL`.
pub const SUPPLE: f32 = 0.6;
pub const RUNS: f32 = 4.4;
pub const WALKS: f32 = 0.1;
pub const USUAL: f32 = 0.55;
/// A cat that is not fit at all makes fat of so much of what it eats, times `USUAL`, and a very fit one burns that.
pub const SLUGGISH: f32 = 3.2;
/// A fat one has more to carry about, and needs so much more for every shape. That is why it does not get fatter and fatter.
pub const CARRIED: f32 = 0.25;
/// So much of the hunger of a breed and an age is what they burn, and so much more a kitten needs to grow.
pub const HEARTY: f32 = 0.3;
pub const GROWS: f32 = 0.5;

// What it does about it.

/// It asks from here on, 1 is an empty stomach.
pub const HUNGRY: f32 = 0.6;
pub const THIRSTY: f32 = 0.6;
/// It gets drowsy from here on, 1 is dead tired: it yawns, its lids droop, and it has no head for games. And below this it has slept enough.
pub const DROWSY: f32 = 0.77;
pub const RESTED: f32 = 0.06;
/// Whoever sleeps deeper than that does not get up for a meal.
pub const SOUND: f32 = 0.5;
/// A full belly makes sleepy, by so much for a whole stomach.
pub const LULLS: f32 = 0.12;
/// From here on it thinks of nothing else.
pub const PARCHED: f32 = 0.95;
/// Between two requests, and after three in vain.
pub const ASKS: f32 = 8.0 * MINUTE;
pub const GIVES_UP: f32 = 20.0 * MINUTE;
/// A bowl stays for so many seconds. What the cat has not touched goes back into the fridge, and the rest is gone.
pub const DISH_STAYS: f32 = 30.0;
/// If the cat wants it and is only busy with something else, it stays for so many more.
pub const DISH_WAITS: f32 = 5.0 * MINUTE;

// What it thinks of you.

/// The same kindness counts once in so long.
pub const AGAIN: f32 = 20.0 * MINUTE;
/// Points it loses in an hour of an empty stomach.
pub const NEGLECT: f32 = 1.0;

// The kitchen.

pub const FRIDGE: u32 = 10;
/// How often you can cook each food before you have to wait, from kibble to salmon, and how long it takes until there is one more of it.
/// The better it is, the fewer there are and the longer it takes. All together they are 12.
/// A cat eats about 1.5 to 2 portions in an hour, and of kibble alone 2.6. The two best fish are less than a fifth of that, and kibble alone is more than
/// enough: nobody has to let it go hungry, and nobody can feed it on salmon only. What comes of these numbers in whole days is in `life::days`.
pub const GOES: [u32; 6] = [3, 3, 2, 2, 1, 1];
pub const RESTS: [f32; 6] = [15.0 * MINUTE, 30.0 * MINUTE, 1.0 * HOUR, 3.0 * HOUR, 5.0 * HOUR, 8.0 * HOUR];
/// What it costs to learn each of them, once and for all your cats. Kibble everybody can cook as soon as the cat is old enough for it.
pub const DISHES: [u32; 6] = [0, 3, 4, 5, 5, 6];

// The coins.

/// So many there are to begin with.
pub const GIFT: u32 = 30;
/// It finds a few that often, if it neither keeps away from you nor clings to you, and so many.
pub const FINDS: f32 = 30.0 * MINUTE;
pub const FEW: u32 = 3;
/// As agile as can be it finds them so much faster. If it is not at all, it is as fast as ever.
pub const FASTER: f32 = 1.5;
/// A whole pile of them: after so long with you.
pub const TOGETHER: f32 = 2.0 * HOUR;
pub const PILE: u32 = 20;
/// What it brings on its birthday: every year on the day it came to you, by the calendar. Nobody tells you before.
pub const PARTY: u32 = 200;
/// So many piles wait for you at most. Until you pick one up it looks for no more.
pub const PILES: usize = 3;
/// There is one to win at the stove that often, and so much it is worth.
pub const BAKES: f32 = 20.0 * MINUTE;
pub const TREAT: u32 = 2;
/// Nobody comes by more than that in an hour, whatever they do: it is 27 at the very most, and was 37 until 0.2.7, when there was a whole pile every hour, with a cat that is as fond of you and as agile as can be and every one from the stove.
/// The hours from before 2027-01-02 count for `ONCE`, see `Purse::open`. It must not go below what the hours since then have brought. Whoever turns the numbers above has to look at this one. What is more than that, and no present, did not come from the cat: see `Purse::honest`.
pub const HOURLY: u32 = 35;
/// And so many it was for the hours before that.
pub const ONCE: u32 = 40;
/// Whoever is caught with more loses so many in a hundred of the coins that are left. The card says so, too: see `notice.rs`.
pub const FINE: u32 = 36;
/// For a birthday it has to have been with you for so long since the one before. The clock of the computer alone makes nobody older.
pub const YEARLY: f32 = 10.0 * HOUR;
/// It waits that long for an occasion to bring them. Then it goes and gets them, and is gone from and to.
pub const PUTS_OFF: f32 = 2.0 * MINUTE;
pub const FETCHES: (f32, f32) = (5.0, 8.0);
