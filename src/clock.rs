//! How fast it all goes. Every number of the care for the cat is here, so that you can turn them.
//! A cat of this kind ages many times faster than a real one, and only while the program runs. Its days are another matter: it gets hungry, thirsty and
//! sleepy like a real cat, only three times as fast. But it sleeps a third less than one, so that there is more of it to see, and at any hour of the day alike.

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
/// From full to an empty stomach, awake. Asleep it takes twice as long. So it asks for a meal about eight hours after the
/// last one, as a cat does that is fed three times a day: here that is after a good two and a half.
pub const EMPTIES: f32 = 13.5 * HOUR / FAST;
/// The same for water. It drinks every five or six hours, here every two or a bit less.
pub const DRIES: f32 = 8.6 * HOUR / FAST;
/// Awake for so long it is dead tired, and asleep for so long it has slept enough. It goes to bed before it is that tired, so it is awake for about
/// 25 minutes, and sleeps for about 14: a bit more than a third of the time, and a kitten two fifths. In life it would be more than half.
/// Whoever turns these has to look at everything below that goes by how long it is up: hunger, thirst, `STIFFENS`, and what running and walking do.
pub const TIRES: f32 = 135.0 * MINUTE / FAST;
pub const SLEEPS: f32 = 54.0 * MINUTE / FAST;
/// Half of how agile it is is gone after that time, awake. So every food has its own height at which it stays, and only the best of it comes near the top.
pub const STIFFENS: f32 = 2.7 * HOUR;
/// From neat to shaggy. Long hair is quicker.
pub const SHAGS: f32 = 4.0 * HOUR;
pub const LONG_HAIR: f32 = 1.6;
/// An ordinary portion fills so much of the stomach.
pub const PORTION: f32 = 0.6;
/// From so many months on it eats what grown cats eat, two hours after a kitten has come. Until then there is only milk and porridge for it.
pub const WEANED: f64 = 3.0;
/// What a whole portion of each food gives, from kibble to salmon and then milk and porridge, in points of 100: for the stomach, and against thirst. It is the same for every cat.
/// As in life there is a lot of water in what comes out of a tin, some in fish, and dry food takes more than it brings.
pub const FILLS: [i32; 8] = [60, 65, 45, 50, 55, 60, 45, 60];
pub const WETS: [i32; 8] = [-10, -5, 25, 25, 15, 15, 40, 20];
/// And how agile it gets: the better the food, the more so. It finds coins the faster.
pub const AGILE: [i32; 8] = [5, 10, 15, 25, 35, 50, 5, 10];
/// The same for a whole bowl of water.
pub const WATER: i32 = 70;
/// Above full it is digested that fast: half of it is gone after so long. All of that becomes fat.
pub const SETTLES: f32 = 13.0 * MINUTE;

/// It has to go once so many portions have gone through it, and one of them takes that long: about once after every meal, a few minutes later.
/// In life that takes the better part of a day, but nobody would ever see it then.
pub const HEAVY: f32 = 0.75;
pub const PASSES: f32 = 5.0 * MINUTE;
/// How long it is outside for that, from and to.
pub const BUSY: (f32, f32) = (20.0, 30.0);

// Its weight. A shape is one step: skinny, thin, just right, chubby, a ball.

/// So many portions too many are one shape more. It lives on some of that meanwhile, so it takes about three.
pub const SHAPE: f32 = 2.2;
/// One shape less after so long of running, of walking, and of an empty stomach.
pub const RUNS_OFF: f32 = 52.0 * MINUTE;
pub const WALKS_OFF: f32 = 10.0 * HOUR;
pub const STARVES: f32 = 2.0 * HOUR;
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
/// A full belly makes sleepy, by so much for a whole portion.
pub const LULLS: f32 = 0.15;
/// From here on it thinks of nothing else.
pub const PARCHED: f32 = 0.95;
/// Between two requests, and after three in vain.
pub const ASKS: f32 = 8.0 * MINUTE;
pub const GIVES_UP: f32 = 20.0 * MINUTE;
/// A bowl stays for so many seconds, whether the cat takes from it or not, and what was in it is gone.
pub const DISH_STAYS: f32 = 30.0;

// What it thinks of you.

/// The same kindness counts once in so long.
pub const AGAIN: f32 = 20.0 * MINUTE;
/// Points it loses in an hour of an empty stomach.
pub const NEGLECT: f32 = 1.0;

// The kitchen.

pub const FRIDGE: u32 = 10;
/// How often you can cook each food before you have to wait, from kibble to salmon, and how long it takes until there is one more of it.
/// The better it is, the fewer there are and the longer it takes. All together they are 12.
/// A cat eats about 0.4 portions in an hour. The two best fish are a third to two thirds of that, and kibble alone is more than enough: nobody has to
/// let it go hungry, and nobody can feed it on salmon only. What comes of these numbers in whole days is in `life::days`.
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
/// A whole pile of them: after so long with you, and whenever it is fonder of you than it ever was. That is most of what there is, and the prices go by it.
pub const TOGETHER: f32 = 1.0 * HOUR;
pub const PILE: u32 = 20;
/// What it brings on its birthday: every year on the day it came to you, by the calendar. Nobody tells you before.
pub const PARTY: u32 = 200;
/// So many piles wait for you at most. Until you pick one up it looks for no more.
pub const PILES: usize = 3;
/// There is one to win at the stove that often, and so much it is worth.
pub const BAKES: f32 = 20.0 * MINUTE;
pub const TREAT: u32 = 2;
/// It waits that long for an occasion to bring them. Then it goes and gets them, and is gone from and to.
pub const PUTS_OFF: f32 = 2.0 * MINUTE;
pub const FETCHES: (f32, f32) = (5.0, 8.0);
