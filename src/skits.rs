//! Little scenes a cat plays: steps that follow one another, and when each of them fits.
use crate::breed::{Who, BREEDS};
use crate::pose::Act;
use crate::props::Prop;
use crate::world::Spot;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gait {
    Walk,
    Run,
    /// Tail up, pleased with itself.
    Trot,
    /// Low, after something.
    Sneak,
    Hop,
}
impl Gait {
    pub const ALL: [Gait; 5] = [Gait::Walk, Gait::Run, Gait::Trot, Gait::Sneak, Gait::Hop];
    pub fn act(self) -> Act {
        match self {
            Gait::Walk => Act::Walk,
            Gait::Run => Act::Run,
            Gait::Trot => Act::Trot,
            Gait::Sneak => Act::Sneak,
            Gait::Hop => Act::Hop,
        }
    }
    /// Units of the cat in a second, and in one stride. A stride is as long as the paws reach in it: see `pose::foot`.
    pub fn speed(self) -> (f32, f32) {
        match self {
            Gait::Walk => (80.0, 36.2),
            Gait::Run => (300.0, 84.7),
            Gait::Trot => (118.0, 41.4),
            Gait::Sneak => (42.0, 27.8),
            Gait::Hop => (120.0, 48.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Do this for so many seconds.
    Do(Act, f32),
    /// That many units ahead, or back.
    Go(f32, Gait),
    /// Look the other way.
    Turn,
    /// Look at what frightens it, or away from that.
    Eye,
    Shun,
    /// Down in front of the bar, and up on it again.
    Down,
    Up,
    /// Look to the right (1) or to the left (-1).
    Face(f32),
    /// Look at your hand, or away from it.
    You,
    Away,
    /// A jump ahead, on the same ground.
    Leap,
    /// Behind the icon of the app that is right here: to look over it now and then, or to be gone altogether.
    Hide(bool),
    /// In the playroom: up to there, by whatever way leads to it.
    Mount(Spot),
    /// Go to the nearest of these that it can get at, and do this to it.
    At(&'static [Prop], Act, f32),
    /// A toy out of the chest.
    Fling,
}
use Step::*;

/// How long it does something that you asked for.
pub fn lasts(a: Act) -> f32 {
    match a {
        Act::Startle => 1.1,
        Act::Shake => 1.3,
        Act::Meow => 1.5,
        Act::Pounce | Act::Swipe => 1.6,
        Act::Sneeze => 1.7,
        Act::Five => 2.0,
        Act::Yawn => 2.1,
        Act::Flip => 1.85,
        Act::Skid => 1.1,
        Act::Circle => 6.0,
        Act::Wink => 2.5,
        Act::Bow => 2.8,
        // Twice round, or twice puzzled.
        Act::Oiia => 2.0 * crate::antics::OIIA,
        Act::Huh => 3.0,
        Act::SideEye => 4.4,
        Act::Drool => 2.0 * crate::antics::DROOL,
        Act::Ascend | Act::Load => 6.0,
        Act::Stretch => 2.2,
        Act::Hiss | Act::Arch | Act::Cheer => 2.4,
        Act::Flat | Act::Flop => 3.0,
        Act::Nod => 8.4,
        Act::Sit | Act::Loaf | Act::Sphinx | Act::Side | Act::Sprawl | Act::Chin => 14.0,
        Act::Sleep | Act::Dream | Act::Upside => 30.0,
        _ => 4.6,
    }
}
/// What it does when you ask for this one. `deep`: there is something to climb up.
pub fn show(a: Act, deep: bool) -> Vec<Step> {
    if let Some(g) = Gait::ALL.into_iter().find(|g| g.act() == a) {
        let far = g.speed().0 * 1.5;
        return vec![Go(far, g), Turn, Go(far, g), Turn, Do(Act::Sit, 3.0)];
    }
    match a {
        Act::Jump => vec![Leap, Turn, Leap, Do(Act::Sit, 3.0)],
        Act::Skid => vec![Go(130.0, Gait::Run), Do(a, 1.1), Turn, Go(130.0, Gait::Run), Do(a, 1.1), Do(Act::Sit, 3.0)],
        Act::Climb if deep => vec![Down, Do(Act::LookUp, 0.7), Up, Do(Act::Proud, 2.4)],
        Act::Sleep | Act::Dream | Act::Upside => vec![Do(a, lasts(a)), Do(Act::Stretch, 2.2), Do(Act::Sit, 4.0)],
        _ => vec![Do(a, lasts(a)), Do(Act::Sit, 3.0)],
    }
}

/// A cat that is on its hind legs all the time is no cat. So this is how often it really does that of its own accord;
/// otherwise it does the same sitting or on all fours. At a post or at a toy that hangs high it stands up as it likes.
pub const UPRIGHT: f32 = 0.1;
/// What to do instead of something on the hind legs. `None`: it is not.
pub fn on_all_fours(a: Act) -> Option<Act> {
    Some(match a {
        Act::Cheer => Act::Wave,
        Act::Beg => Act::Plead,
        Act::Meerkat => Act::Listen,
        Act::Dance => Act::Knead,
        Act::Box => Act::Swipe,
        Act::Bow => Act::Proud,
        _ => return None,
    })
}
/// What a kitten does instead of something that only comes with the years: to be proud, to sulk, to give a paw, to chatter at birds, to perform, and all
/// that it would know from the internet. `None`: this one it does like any cat.
pub fn as_a_kitten(a: Act) -> Option<Act> {
    Some(match a {
        Act::Proud | Act::Polite => Act::Sit,
        Act::Sulk => Act::Chin,
        Act::Beckon | Act::Five => Act::Wave,
        Act::Wink => Act::Blink,
        Act::Bow => Act::Stretch,
        Act::Dance | Act::Bongo => Act::Knead,
        Act::Sing | Act::Pop => Act::Meow,
        Act::Flip => Act::Roll,
        Act::Tap | Act::Vibe => Act::Listen,
        Act::Chatter | Act::Ascend => Act::LookUp,
        Act::Oiia | Act::Huh | Act::SideEye => Act::Tilt,
        Act::Cry | Act::Grumpy => Act::Plead,
        Act::Happy => Act::Purr,
        Act::Scolded => Act::Crouch,
        Act::Shock => Act::Startle,
        Act::Drool => Act::Blep,
        Act::Cough => Act::Sneeze,
        Act::Load => Act::Nod,
        _ => return None,
    })
}
impl Step {
    pub fn on_all_fours(self) -> Step {
        match self {
            Do(a, time) => Do(on_all_fours(a).unwrap_or(a), time),
            At(of, a, time) => At(of, on_all_fours(a).unwrap_or(a), time),
            s => s,
        }
    }
}

/// How often it is chosen among the others, and what happens.
pub type Skit = (f32, &'static [Step]);

/// It has seen them on your screen.
pub const MEMES: &[Skit] = &[
    (1.2, &[Do(Act::Oiia, 2.0 * crate::antics::OIIA), Do(Act::Flat, 1.6), Do(Act::Sit, 4.0)]),
    (1.0, &[Do(Act::Pop, 3.3), Do(Act::Tilt, 2.0)]),
    (0.8, &[Do(Act::Cry, 4.6), Do(Act::Groom, 3.0)]),
    (1.2, &[Do(Act::Huh, 3.0), Do(Act::Sit, 5.0)]),
    (1.0, &[Do(Act::Happy, 4.5), Do(Act::Sit, 4.0)]),
    (1.0, &[Do(Act::Vibe, 7.6), Do(Act::Blink, 3.0)]),
    (1.0, &[Do(Act::Grumpy, 7.0), Do(Act::Loaf, 12.0)]),
    (0.8, &[Do(Act::Scolded, 5.0), Do(Act::Huh, 3.0), Do(Act::Sit, 4.0)]),
    (1.2, &[Do(Act::SideEye, 4.4), Do(Act::Sit, 5.0)]),
    (0.8, &[Do(Act::Polite, 5.0), Do(Act::SideEye, 4.4), Do(Act::Polite, 3.0)]),
    (0.7, &[Do(Act::Shock, 2.6), Do(Act::SideEye, 4.4)]),
    (1.0, &[Do(Act::Bongo, 6.0), Do(Act::Vibe, 3.8), Do(Act::Proud, 2.4)]),
    (1.0, &[Do(Act::Drool, 2.0 * crate::antics::DROOL), Do(Act::Bib, 3.0)]),
    (0.8, &[Do(Act::Cough, 4.6), Do(Act::Shake, 1.3), Do(Act::Sit, 4.0)]),
    (0.8, &[Do(Act::Ascend, 6.0), Do(Act::Tilt, 2.0), Do(Act::Sit, 4.0)]),
    (1.2, &[Do(Act::Load, 7.4), Do(Act::Huh, 3.0), Do(Act::Sit, 4.0)]),
];

/// When there is nothing else to do.
pub const IDLE: &[Skit] = &[
    (4.0, &[Do(Act::Sit, 9.0)]),
    (3.0, &[Do(Act::Loaf, 22.0)]),
    (2.0, &[Do(Act::Sphinx, 18.0)]),
    (1.4, &[Do(Act::Side, 16.0), Do(Act::Stretch, 2.2)]),
    (1.0, &[Do(Act::Sprawl, 16.0)]),
    (1.4, &[Do(Act::Listen, 4.0), Do(Act::Tilt, 3.2), Do(Act::Sit, 5.0)]),
    (1.2, &[Do(Act::Blink, 6.2), Do(Act::Sit, 5.0)]),
    (1.0, &[Do(Act::Yawn, 2.1), Do(Act::Loaf, 15.0)]),
    // Something flies there, and only the cat can see it.
    (1.2, &[Do(Act::LookUp, 3.5), Do(Act::Chatter, 2.4), Do(Act::Pounce, 1.6), Do(Act::Tilt, 2.6), Do(Act::Sit, 4.0)]),
    (0.8, &[Do(Act::LookUp, 2.4), Do(Act::Box, 1.8), Do(Act::LookUp, 1.8), Do(Act::Groom, 3.0)]),
    // There was nothing. It meant to do that.
    (0.8, &[Do(Act::Sneak, 0.4), Go(60.0, Gait::Sneak), Do(Act::Pounce, 1.5), Do(Act::LookBack, 1.6), Do(Act::Bib, 3.0)]),
    (0.9, &[Do(Act::Spin, 4.6), Do(Act::Sit, 1.4), Do(Act::Tilt, 2.4)]),
    (0.5, &[Do(Act::Spin, 4.6), Do(Act::Flop, 2.6), Do(Act::Belly, 4.0), Do(Act::Shake, 1.3)]),
    // Half past mad: up and down, and then flat.
    (0.7, &[Go(170.0, Gait::Run), Turn, Go(210.0, Gait::Run), Turn, Go(120.0, Gait::Run), Do(Act::Sprawl, 7.0)]),
    (0.6, &[Do(Act::Sneeze, 1.7), Do(Act::Sit, 1.0), Do(Act::Shake, 1.3), Do(Act::Sit, 5.0)]),
    (0.4, &[Do(Act::Hiccup, 5.7), Do(Act::Tilt, 2.4), Do(Act::Sit, 4.0)]),
    (0.8, &[Do(Act::Meerkat, 4.4), Do(Act::Sit, 5.0)]),
    (0.6, &[Do(Act::Flop, 3.0), Do(Act::Roll, 2.0), Do(Act::Belly, 5.0), Do(Act::Sit, 4.0)]),
    (0.4, &[Do(Act::Dance, 3.6), Do(Act::Proud, 3.0)]),
    (0.7, &[Do(Act::Proud, 5.0), Do(Act::Sit, 5.0)]),
    (0.5, &[Go(70.0, Gait::Hop), Turn, Go(70.0, Gait::Hop), Do(Act::Sit, 5.0)]),
    (0.7, &[Do(Act::Knead, 4.5), Do(Act::Loaf, 18.0)]),
    (0.4, &[Do(Act::Beckon, 2.6), Do(Act::Sit, 6.0)]),
    (0.4, &[Do(Act::Shy, 4.6), Do(Act::Sphinx, 9.0)]),
    (1.4, &[Do(Act::Chin, 16.0)]),
    (0.7, &[Do(Act::Blep, 6.0), Do(Act::Sit, 4.0)]),
    (0.5, &[Do(Act::Sing, 4.4), Do(Act::Bow, 2.8), Do(Act::Sit, 4.0)]),
    (0.4, &[Do(Act::Flip, 1.85), Do(Act::Proud, 3.0)]),
    // At nothing at all.
    (0.6, &[Do(Act::Listen, 2.6), Do(Act::Crab, 2.8), Go(110.0, Gait::Run), Do(Act::Fluff, 2.4), Do(Act::Groom, 3.0)]),
];
/// All by itself: games that need nothing but a cat.
pub const SOLO: &[Skit] = &[
    // Closer, and closer. Only the cat knows to what.
    (
        2.0,
        &[
            Do(Act::Listen, 1.4),
            Do(Act::Crouch, 1.6),
            Go(46.0, Gait::Sneak),
            Do(Act::Crouch, 1.3),
            Go(34.0, Gait::Sneak),
            Do(Act::Crouch, 1.1),
            Do(Act::Pounce, 1.6),
            Do(Act::Kick, 2.0),
            Do(Act::Proud, 2.4),
        ],
    ),
    (1.4, &[Do(Act::Crouch, 2.2), Do(Act::Pounce, 1.6), Do(Act::Dig, 1.6), Do(Act::Sniff, 1.8), Do(Act::Tilt, 2.4)]),
    (1.0, &[Go(70.0, Gait::Sneak), Do(Act::Crouch, 1.4), Turn, Do(Act::Crouch, 1.0), Leap, Do(Act::Pounce, 1.4), Do(Act::LookBack, 1.6), Do(Act::Groom, 3.0)]),
    // Round and round, until it is right. Or until it is not.
    (1.6, &[Do(Act::Circle, 6.0), Do(Act::Knead, 2.6), Do(Act::Loaf, 9.0)]),
    (1.2, &[Do(Act::Circle, 3.0), Do(Act::Spin, 4.6), Do(Act::Flat, 2.2), Do(Act::Shake, 1.3)]),
    (0.9, &[Do(Act::Sniff, 1.6), Do(Act::Circle, 6.0), Do(Act::Dig, 1.6), Do(Act::Proud, 2.4)]),
    // Something with wings.
    (1.6, &[Do(Act::LookUp, 1.8), Do(Act::Catch, 4.6), Do(Act::Sit, 3.0)]),
    (1.0, &[Do(Act::Catch, 9.2), Leap, Do(Act::LookUp, 1.8), Do(Act::Sulk, 3.0)]),
    // The tail moves by itself. Suspicious.
    (1.6, &[Do(Act::LookBack, 1.6), Do(Act::Bat, 5.0), Do(Act::Spin, 4.6), Do(Act::Sit, 2.0), Do(Act::Tail, 3.0)]),
    (1.0, &[Do(Act::Bat, 3.8), Do(Act::Flop, 2.4), Do(Act::Kick, 2.4), Do(Act::Roll, 2.0), Do(Act::Belly, 3.0)]),
    // Races against nobody.
    (1.3, &[Go(170.0, Gait::Run), Do(Act::Skid, 1.1), Turn, Go(200.0, Gait::Run), Do(Act::Skid, 1.1), Do(Act::Cheer, 1.8)]),
    (0.8, &[Do(Act::Crouch, 1.0), Go(150.0, Gait::Run), Do(Act::Skid, 1.0), Do(Act::Flip, 1.85), Do(Act::Proud, 2.4)]),
    (0.9, &[Do(Act::Box, 1.6), Leap, Turn, Leap, Do(Act::Box, 1.4), Do(Act::Bow, 2.7)]),
    // Hides something, and finds it. What luck.
    (0.9, &[Do(Act::Dig, 2.2), Go(40.0, Gait::Walk), Do(Act::Sit, 1.6), Turn, Go(40.0, Gait::Sneak), Do(Act::Pounce, 1.5), Do(Act::Dance, 2.6)]),
];
/// Washing, from a lick to the whole cat.
pub const CLEAN: &[Skit] = &[
    (2.0, &[Do(Act::Groom, 4.6)]),
    (1.6, &[Do(Act::Groom, 2.4), Do(Act::Wash, 3.6), Do(Act::Groom, 1.8)]),
    (1.2, &[Do(Act::Flank, 4.2)]),
    (1.0, &[Do(Act::Bib, 3.4), Do(Act::Flank, 3.0)]),
    (0.9, &[Do(Act::Leg, 4.8), Do(Act::LookBack, 1.4)]),
    (1.0, &[Do(Act::Tail, 4.6), Do(Act::Blep, 2.4)]),
    (0.6, &[Do(Act::Scratch, 3.0), Do(Act::Shake, 1.3)]),
    (0.5, &[Do(Act::Groom, 2.2), Do(Act::Wash, 3.0), Do(Act::Bib, 2.6), Do(Act::Flank, 3.0), Do(Act::Leg, 3.6), Do(Act::Shake, 1.3), Do(Act::Proud, 3.0)]),
];
/// To bed, in all the ways there are.
pub const BED: &[Skit] = &[
    (2.0, &[Do(Act::Yawn, 2.1), Do(Act::Loaf, 7.0), Do(Act::Sleep, 48.0)]),
    (1.2, &[Do(Act::Nod, 8.4), Do(Act::Sleep, 50.0)]),
    (1.2, &[Do(Act::Knead, 3.0), Do(Act::Circle, 6.0), Do(Act::Loaf, 4.0), Do(Act::Sleep, 48.0)]),
    (1.0, &[Do(Act::Yawn, 2.1), Do(Act::Side, 7.0), Do(Act::Dream, 42.0)]),
    (0.7, &[Do(Act::Flop, 2.6), Do(Act::Belly, 5.0), Do(Act::Upside, 40.0)]),
];
/// It can hardly keep its eyes open.
pub const SLEEPY: &[Skit] = &[
    (2.0, &[Do(Act::Yawn, 2.1), Do(Act::Loaf, 22.0)]),
    (1.6, &[Do(Act::Loaf, 12.0), Do(Act::Nod, 8.4), Do(Act::Loaf, 10.0)]),
    (1.4, &[Do(Act::Blink, 6.2), Do(Act::Chin, 24.0)]),
    (1.2, &[Do(Act::Sit, 6.0), Do(Act::Nod, 8.4), Do(Act::Yawn, 2.1), Do(Act::Sphinx, 14.0)]),
    (1.0, &[Do(Act::Knead, 5.0), Do(Act::Loaf, 20.0)]),
    (1.0, &[Do(Act::Groom, 4.6), Do(Act::Yawn, 2.1), Do(Act::Side, 18.0)]),
    (0.7, &[Do(Act::Stretch, 2.2), Do(Act::Yawn, 2.1), Do(Act::Sprawl, 18.0)]),
];
/// There is nothing in its bowl. It has a look, all the same.
pub const PROWLS: &[Skit] = &[
    (1.6, &[Do(Act::Sniff, 2.4), Do(Act::Tilt, 2.4), You, Do(Act::Sit, 6.0)]),
    (1.2, &[Do(Act::Sniff, 1.8), Go(40.0, Gait::Walk), Turn, Go(40.0, Gait::Walk), Do(Act::Sniff, 1.8), You, Do(Act::Plead, 3.6), Do(Act::Loaf, 9.0)]),
    (1.0, &[Do(Act::Sniff, 1.6), Do(Act::Dig, 1.6), You, Do(Act::Meow, 1.5), Do(Act::Sit, 7.0)]),
    (0.8, &[Do(Act::Sniff, 2.0), Do(Act::Blep, 2.4), Do(Act::Loaf, 12.0)]),
];
/// And up again.
pub const WAKE: &[Skit] = &[
    (2.0, &[Do(Act::Stretch, 2.2), Do(Act::Sit, 4.0)]),
    (1.5, &[Do(Act::Yawn, 2.1), Do(Act::Stretch, 2.2), Do(Act::Shake, 1.3)]),
    (0.8, &[Do(Act::Blink, 3.2), Do(Act::Yawn, 2.1), Do(Act::Rake, 1.8)]),
];
/// On an island, or anywhere away from home.
pub const OUT: &[Skit] = &[
    (2.6, &[Do(Act::Sit, 7.0)]),
    (2.2, &[Do(Act::Swipe, 1.6), Do(Act::Tilt, 2.4)]),
    (1.6, &[Do(Act::Knead, 4.0)]),
    (1.4, &[Do(Act::Loaf, 14.0)]),
    (1.2, &[Do(Act::Sphinx, 12.0)]),
    (1.6, &[Do(Act::Sniff, 2.6), Go(46.0, Gait::Walk), Do(Act::Sniff, 2.2), Do(Act::Sit, 4.0)]),
    (1.4, &[Do(Act::Meerkat, 4.4), Do(Act::Sit, 3.0)]),
    (1.2, &[Do(Act::Dig, 2.0), Do(Act::Sniff, 1.6), Do(Act::Dig, 1.6), Do(Act::Tilt, 2.4)]),
    (1.2, &[Do(Act::Rake, 2.6), Do(Act::Stretch, 2.2)]),
    (1.0, &[Do(Act::Rub, 3.6), Do(Act::Blink, 3.2)]),
    (1.0, &[Do(Act::Crouch, 0.9), Do(Act::Pounce, 1.6), Do(Act::Swipe, 1.1), Do(Act::LookBack, 1.6)]),
    (0.8, &[Do(Act::Listen, 3.6), Do(Act::Startle, 1.1), Do(Act::Arch, 1.6), Do(Act::Sniff, 2.2), Do(Act::Groom, 3.0)]),
    (0.8, &[Do(Act::Flop, 3.4), Do(Act::Roll, 2.0), Do(Act::Shake, 1.3)]),
    (0.7, &[Do(Act::Dance, 3.2), Do(Act::Proud, 2.6)]),
    (0.7, &[Go(60.0, Gait::Hop), Turn, Go(60.0, Gait::Hop), Do(Act::Cheer, 1.6)]),
    (0.6, &[Do(Act::Leg, 4.0), Do(Act::LookBack, 1.8), Do(Act::Shy, 3.0)]),
    (0.8, &[Do(Act::Chin, 12.0)]),
];
/// Along the front of the bar. Never long in one place: there are things to click behind it.
pub const BELOW: &[Skit] = &[
    (2.0, &[Down, Go(260.0, Gait::Walk), Do(Act::Sniff, 2.0), Go(220.0, Gait::Walk), Do(Act::LookUp, 1.6), Up]),
    (1.4, &[Do(Act::Sniff, 1.4), Down, Go(420.0, Gait::Trot), Do(Act::Rub, 2.4), Up]),
    (1.2, &[Down, Go(150.0, Gait::Sneak), Do(Act::Pounce, 1.5), Do(Act::LookBack, 1.2), Up]),
    (1.0, &[Down, Go(520.0, Gait::Run), Do(Act::Shake, 1.3), Up]),
    (1.0, &[Down, Go(240.0, Gait::Hop), Do(Act::Meerkat, 2.4), Turn, Go(160.0, Gait::Walk), Up]),
    (0.8, &[Down, Go(180.0, Gait::Walk), Do(Act::Dig, 1.6), Do(Act::Tilt, 1.6), Up]),
    (0.8, &[Down, Go(300.0, Gait::Trot), Turn, Go(300.0, Gait::Trot), Do(Act::Yawn, 2.0), Up]),
];
/// Behind the edge of the bar.
pub const EDGE: &[Skit] = &[(2.0, &[Do(Act::Peek, 6.0)]), (1.0, &[Do(Act::Peek, 2.4), Do(Act::Startle, 0.9), Do(Act::Peek, 4.0)])];

/// Behind the icon of an app, and out again.
pub const HIDE: &[Skit] = &[(1.4, &[Do(Act::LookBack, 1.1), Hide(false)]), (1.0, &[Do(Act::Listen, 0.9), Hide(false)]), (1.0, &[Hide(false)])];
pub const GONE: &[Skit] = &[(1.2, &[Do(Act::LookBack, 1.2), Hide(true)]), (1.0, &[Do(Act::Shy, 1.4), Hide(true)]), (0.8, &[Do(Act::Wink, 1.0), Hide(true)])];
pub const TADA: &[Skit] = &[(1.4, &[Do(Act::Cheer, 1.8)]), (1.0, &[Do(Act::Shake, 1.3), Do(Act::Proud, 2.4)]), (1.0, &[Do(Act::Wave, 2.0)]), (0.8, &[Do(Act::Blep, 2.6)])];
/// You have found it. First it runs.
pub const FOUND: &[Skit] = &[
    (1.4, &[Do(Act::LookBack, 1.4), Do(Act::Sulk, 2.6)]),
    (1.2, &[Turn, Do(Act::Crouch, 0.8), Do(Act::Tail, 2.2)]),
    (1.0, &[Do(Act::Shake, 1.3), Do(Act::Wash, 3.0)]),
    (1.0, &[Turn, Do(Act::Proud, 2.4)]),
    (0.8, &[Do(Act::Flop, 2.4), Do(Act::LookBack, 1.2)]),
];

// What stands in the room.
pub const POST: &[Skit] =
    &[(2.0, &[Face(1.0), Do(Act::Claw, 3.6), Do(Act::Stretch, 2.2)]), (1.0, &[Face(1.0), Do(Act::Sniff, 1.4), Do(Act::Claw, 4.6), Do(Act::Proud, 2.6)]), (1.0, &[Face(1.0), Do(Act::Rub, 3.4)])];
pub const PANE: &[Skit] = &[
    (2.0, &[Do(Act::LookUp, 5.0), Do(Act::Chatter, 3.4), Do(Act::LookUp, 4.0)]),
    (1.0, &[Do(Act::LookUp, 4.0), Do(Act::Meerkat, 3.6), Do(Act::Sit, 4.0)]),
    (0.8, &[Do(Act::Flop, 3.0), Do(Act::Side, 14.0)]),
];
pub const CHEST: &[Skit] = &[(1.5, &[Do(Act::Sniff, 2.4), Do(Act::Dig, 2.4), Do(Act::Tilt, 2.4)]), (1.0, &[Do(Act::Sniff, 1.8), Do(Act::Beg, 3.4), Do(Act::Meow, 1.5)])];
/// Up on the sill, in the sun.
pub const SILL: &[Skit] = &[
    (2.0, &[Mount(Spot::Sill), Do(Act::LookUp, 3.0), Do(Act::Chatter, 3.0), Do(Act::Sit, 5.0)]),
    (1.2, &[Mount(Spot::Sill), Do(Act::Meerkat, 3.4), Do(Act::Chatter, 2.6), Do(Act::Tail, 3.6)]),
    (1.0, &[Mount(Spot::Sill), Do(Act::Stretch, 2.2), Do(Act::Loaf, 16.0)]),
    (0.8, &[Mount(Spot::Sill), Do(Act::Side, 14.0), Do(Act::Yawn, 2.1)]),
];
/// The shelf. There is just enough room between the things.
pub const SHELF: &[Skit] = &[
    (1.6, &[Mount(Spot::Shelf), Do(Act::Sniff, 1.8), Do(Act::Tail, 3.6), Do(Act::Loaf, 10.0)]),
    (1.2, &[Mount(Spot::Shelf), Do(Act::Rub, 3.2), Do(Act::Wash, 3.0), Do(Act::Sit, 5.0)]),
    (0.8, &[Mount(Spot::Shelf), Do(Act::Meerkat, 3.4), Do(Act::Chin, 10.0)]),
];
/// On top of the wardrobe. From there it sees who comes in.
pub const CLOSET: &[Skit] = &[
    (1.6, &[Mount(Spot::Closet), Do(Act::Proud, 3.0), Do(Act::Loaf, 14.0)]),
    (1.2, &[Mount(Spot::Closet), Do(Act::Peek, 4.0), Do(Act::Chin, 12.0)]),
    (1.0, &[Mount(Spot::Closet), Do(Act::Sniff, 1.6), Do(Act::Stretch, 2.2), Do(Act::Side, 14.0)]),
];
/// It sinks in, and stays.
pub const POUF: &[Skit] = &[
    (1.6, &[Mount(Spot::Pouf), Do(Act::Dig, 2.0), Do(Act::Loaf, 16.0)]),
    (1.0, &[Mount(Spot::Pouf), Do(Act::Flop, 2.4), Do(Act::Sprawl, 12.0)]),
];
/// Up the curtain, to where nobody can get it down.
pub const ROD: &[Skit] = &[
    (1.4, &[Mount(Spot::Rod), Do(Act::Meerkat, 3.4), Go(70.0, Gait::Sneak), Do(Act::Meow, 1.5), Do(Act::Sit, 4.0)]),
    (1.0, &[Mount(Spot::Rod), Do(Act::Proud, 3.0), Go(90.0, Gait::Walk), Turn, Go(90.0, Gait::Walk), Do(Act::Sphinx, 8.0)]),
];
/// In among the toys.
pub const RUMMAGE: &[Skit] =
    &[(1.6, &[Mount(Spot::Chest), Do(Act::Peek, 2.6), Fling, Do(Act::Peek, 2.4)]), (1.0, &[Mount(Spot::Chest), Do(Act::Peek, 3.0), Do(Act::Startle, 0.8), Do(Act::Peek, 3.0)])];
/// If it fits, it sits.
pub const CARTON: &[Skit] = &[
    (2.0, &[Do(Act::Sniff, 1.6), Mount(Spot::Carton), Do(Act::Peek, 9.0)]),
    (1.4, &[Do(Act::Crouch, 1.0), Mount(Spot::Carton), Do(Act::Peek, 3.0), Do(Act::Startle, 0.8), Do(Act::Peek, 7.0)]),
    (1.0, &[Do(Act::Sniff, 1.2), Do(Act::Rake, 2.4), Mount(Spot::Carton), Do(Act::Peek, 12.0)]),
];
/// It always gets up again. Cats take that personally.
pub const DOLL: &[Skit] = &[
    (1.6, &[At(ROLY, Act::Swipe, 0.5), Do(Act::Startle, 0.9), Do(Act::Tilt, 2.0), At(ROLY, Act::Swipe, 0.8), Do(Act::Sit, 2.6)]),
    (1.4, &[At(ROLY, Act::Sniff, 1.4), At(ROLY, Act::Box, 2.4), Do(Act::Hiss, 1.0), At(ROLY, Act::Box, 1.6), Do(Act::Sulk, 3.4)]),
    (0.8, &[At(ROLY, Act::Nudge, 5.4), Do(Act::Plead, 2.4)]),
];
/// After the big ball, wherever it has rolled to.
pub const BALL: &[Skit] = &[
    (1.6, &[At(BEACH, Act::Swipe, 0.45), At(BEACH, Act::Swipe, 0.45), At(BEACH, Act::Swipe, 0.45), At(BEACH, Act::Pounce, 1.4), Do(Act::Proud, 2.4)]),
    (1.0, &[At(BEACH, Act::Nudge, 2.7), At(BEACH, Act::Swipe, 0.45), At(BEACH, Act::Box, 1.4), Do(Act::Sprawl, 5.0)]),
];
const ROLY: &[Prop] = &[Prop::Doll];
const BEACH: &[Prop] = &[Prop::Ball];
/// The ball that hangs from the tree.
pub static BOB: &[Skit] = &[(2.0, &[Face(1.0), Do(Act::Box, 3.0), Do(Act::Tilt, 2.0)]), (1.0, &[Face(1.0), Do(Act::Crouch, 0.8), Do(Act::Box, 2.4), Do(Act::Hiss, 1.0), Do(Act::Box, 1.4)])];

// What you do to it.
pub const POKED: &[Skit] = &[
    (2.0, &[Do(Act::Wave, 1.9)]),
    (1.6, &[Do(Act::Cheer, 1.9)]),
    (2.4, &[Do(Act::Meow, 1.5)]),
    (1.4, &[Do(Act::Five, 2.0)]),
    (1.2, &[Do(Act::Tilt, 2.6)]),
    (1.0, &[Do(Act::Beckon, 2.2)]),
    (1.0, &[Do(Act::Blink, 3.0)]),
    (0.9, &[Do(Act::Beg, 2.4)]),
    (0.9, &[Do(Act::Startle, 1.1), Do(Act::Sit, 1.5)]),
    (0.8, &[Do(Act::Dance, 2.6)]),
    (0.8, &[Do(Act::Flop, 2.4), Do(Act::Belly, 3.0)]),
    (0.6, &[Do(Act::Shy, 3.4)]),
    (0.6, &[Do(Act::Roll, 2.0), Do(Act::Cheer, 1.4)]),
    (0.5, &[Do(Act::Rub, 2.6)]),
    (1.4, &[Do(Act::Wink, 2.4)]),
    (0.9, &[Do(Act::Blep, 2.8)]),
    (0.7, &[Do(Act::Plead, 3.2)]),
    (0.6, &[Do(Act::Bow, 2.7)]),
];
/// Thrown, for the first time: what was that?
pub const SHAKEN: &[Skit] = &[
    (1.4, &[Do(Act::Shake, 1.3), You, Do(Act::Crouch, 1.2), Do(Act::SideEye, 3.0), Do(Act::Groom, 3.0)]),
    (1.2, &[Do(Act::Startle, 0.9), Do(Act::Shake, 1.3), You, Do(Act::SideEye, 3.4), Do(Act::Bib, 2.8)]),
    (1.0, &[Do(Act::Fluff, 1.8), Do(Act::Shake, 1.3), Away, Go(70.0, Gait::Walk), Do(Act::Flank, 3.2)]),
];
/// Again? It tells you what it thinks of that.
pub const OFFENDED: &[Skit] = &[
    (1.4, &[Do(Act::Shake, 1.3), You, Do(Act::Hiss, 1.5), Away, Go(90.0, Gait::Walk), Do(Act::Sulk, 6.0)]),
    (1.2, &[You, Do(Act::Arch, 1.6), Do(Act::Hiss, 1.2), Do(Act::Grumpy, 4.0), Do(Act::Sulk, 4.0)]),
    (1.0, &[Do(Act::Shake, 1.3), You, Do(Act::Hiss, 1.2), Do(Act::Tap, 3.2), Do(Act::Sulk, 5.0)]),
];
/// And now it has had it.
pub const FURIOUS: &[Skit] = &[
    (1.4, &[You, Do(Act::Arch, 1.2), Do(Act::Hiss, 1.5), Do(Act::Swipe, 0.8), Away, Go(170.0, Gait::Run), Do(Act::Sulk, 8.0)]),
    (1.2, &[You, Do(Act::Hiss, 1.4), Do(Act::Swipe, 0.8), Do(Act::Hiss, 1.0), Away, Go(200.0, Gait::Run), You, Do(Act::Crouch, 1.6), Do(Act::Grumpy, 5.0)]),
    (1.0, &[You, Do(Act::Crab, 2.0), Do(Act::Hiss, 1.4), Do(Act::Swipe, 0.8), Do(Act::Sulk, 8.0)]),
];
/// No strength left, not even to be angry.
pub const WORN: &[Skit] = &[
    (1.4, &[Do(Act::Flop, 2.6), Do(Act::Sprawl, 9.0), Do(Act::Side, 7.0), Do(Act::Sleep, 20.0)]),
    (1.2, &[Do(Act::Crouch, 0.7), Do(Act::Sprawl, 10.0), Do(Act::Chin, 6.0), Do(Act::Sleep, 20.0)]),
    (1.0, &[Do(Act::Sit, 2.0), Do(Act::Nod, 4.2), Do(Act::Sprawl, 8.0), Do(Act::Sleep, 22.0)]),
];
/// It is still tired.
pub const RESTING: &[Skit] = &[(1.4, &[Do(Act::Sprawl, 9.0)]), (1.2, &[Do(Act::Chin, 9.0)]), (1.0, &[Do(Act::Side, 9.0)]), (0.8, &[Do(Act::Loaf, 9.0)])];
/// And still offended.
pub const SULKING: &[Skit] = &[
    (1.6, &[Do(Act::Sulk, 8.0)]),
    (1.2, &[You, Do(Act::Grumpy, 5.0), Do(Act::Sulk, 4.0)]),
    (1.0, &[You, Do(Act::SideEye, 3.4), Do(Act::Tap, 3.2)]),
    (1.0, &[Away, Do(Act::Flank, 3.4), Do(Act::Grumpy, 4.0)]),
];
/// Do not come near it now: a click, or a hand on its fur.
pub const SNAPS: &[Skit] = &[
    (1.4, &[You, Do(Act::Hiss, 1.2), Do(Act::Swipe, 0.8), Do(Act::Sulk, 5.0)]),
    (1.2, &[You, Do(Act::Swipe, 0.8), Do(Act::Hiss, 1.0), Away, Go(90.0, Gait::Walk), Do(Act::Sulk, 5.0)]),
    (1.0, &[You, Do(Act::Arch, 1.4), Do(Act::Hiss, 1.2), Do(Act::Grumpy, 4.0)]),
];
/// It has not quite forgotten yet.
pub const TOUCHY: &[Skit] =
    &[(1.4, &[You, Do(Act::SideEye, 3.2), Do(Act::Grumpy, 3.0)]), (1.0, &[Do(Act::LookBack, 1.2), Do(Act::Sulk, 4.0)]), (0.9, &[You, Do(Act::Tap, 3.2), Do(Act::SideEye, 2.6)])];
/// One eye opens. Not now.
pub const TOO_TIRED: &[Skit] = &[(1.4, &[Do(Act::Chin, 4.0), Do(Act::Sleep, 14.0)]), (1.0, &[Do(Act::Sprawl, 6.0), Do(Act::Sleep, 12.0)]), (0.8, &[Do(Act::Side, 5.0), Do(Act::Sleep, 12.0)])];
/// You have not looked at it for a long time.
pub const MISSING: &[Skit] = &[
    (1.6, &[Do(Act::LookUp, 1.8), Do(Act::Meow, 1.5), Do(Act::Plead, 3.6), Do(Act::Sit, 6.0)]),
    (1.4, &[Do(Act::LookUp, 1.4), Do(Act::Beckon, 2.6), Do(Act::Tilt, 2.4), Do(Act::Sit, 6.0)]),
    (1.2, &[Do(Act::Rub, 3.2), Do(Act::LookUp, 2.0), Do(Act::Blink, 3.2), Do(Act::Sit, 5.0)]),
    (1.0, &[Do(Act::Wave, 1.9), Do(Act::LookUp, 2.0), Do(Act::Wave, 1.9), Do(Act::Sit, 6.0)]),
    (0.8, &[Do(Act::Flop, 2.6), Do(Act::Belly, 5.0), Do(Act::LookUp, 2.0), Do(Act::Sit, 4.0)]),
];
/// Again and again.
pub const PESTERED: &[Skit] = &[
    (2.0, &[Do(Act::Hiss, 1.4), Do(Act::Sulk, 7.0)]),
    (1.2, &[Do(Act::Arch, 1.8), Go(-90.0, Gait::Run), Do(Act::Sulk, 6.0)]),
    (1.0, &[Do(Act::Box, 1.6), Do(Act::Proud, 2.6)]),
    (0.8, &[Do(Act::Sulk, 8.0)]),
    (0.8, &[Do(Act::Tap, 4.6), Do(Act::Sulk, 4.0)]),
    (1.0, &[Do(Act::Crab, 2.2), Do(Act::Hiss, 1.0), Do(Act::Sulk, 5.0)]),
];
/// Two clicks, one right after the other: a trick.
pub const TRICKS: &[Skit] = &[
    (2.4, &[Do(Act::Flip, 1.85), Do(Act::Bow, 2.7)]),
    (1.0, &[Do(Act::Flip, 1.85), Do(Act::Flip, 1.85), Do(Act::Cheer, 1.8)]),
    (1.0, &[Do(Act::Dance, 2.8), Do(Act::Flip, 1.85), Do(Act::Proud, 2.4)]),
    (0.8, &[Do(Act::Sing, 4.0), Do(Act::Bow, 2.7)]),
    (0.7, &[Do(Act::Roll, 2.0), Do(Act::Five, 2.0), Do(Act::Wink, 1.8)]),
];
/// Shaken out of its sleep.
pub const ROUSED: &[Skit] =
    &[(2.0, &[Do(Act::Stretch, 2.2)]), (1.2, &[Do(Act::Yawn, 2.1), Do(Act::Sit, 3.0)]), (0.8, &[Do(Act::Startle, 1.0), Do(Act::Tilt, 2.4)]), (0.6, &[Do(Act::Sulk, 4.0), Do(Act::Loaf, 12.0)])];
/// Stroked for a while.
pub const PETTED: &[Skit] = &[
    (2.0, &[Do(Act::Blink, 3.0), Do(Act::Loaf, 9.0)]),
    (1.6, &[Do(Act::Rub, 3.4), Do(Act::Sit, 3.0)]),
    (1.4, &[Do(Act::Flop, 2.6), Do(Act::Belly, 6.0)]),
    (1.0, &[Do(Act::Knead, 4.0), Do(Act::Loaf, 9.0)]),
    (0.8, &[Do(Act::Beg, 2.6)]),
];
/// Stroked for too long. Every cat has had enough at some point.
pub const ENOUGH: &[Skit] =
    &[(1.6, &[Do(Act::Swipe, 0.8), Do(Act::Bib, 2.8)]), (1.2, &[Do(Act::Hiss, 1.0), Go(-70.0, Gait::Trot), Do(Act::Flank, 3.0)]), (0.8, &[Do(Act::Shake, 1.3), Do(Act::Tap, 2.4), Do(Act::Sit, 3.0)])];
/// The belly was a trap.
pub const TRAP: &[Skit] = &[(1.6, &[Do(Act::Kick, 2.4), Do(Act::Wink, 2.2)]), (1.0, &[Do(Act::Kick, 1.8), Do(Act::Belly, 3.0)])];
/// Brushed, with the wheel.
pub const BRUSHED: &[Skit] =
    &[(1.4, &[Do(Act::Shake, 1.3), Do(Act::Proud, 3.6)]), (1.0, &[Do(Act::Purr, 1.6), Do(Act::Flop, 2.6), Do(Act::Belly, 5.0)]), (0.8, &[Do(Act::Tail, 3.4), Do(Act::Blink, 3.0)])];
/// A finger held out to its nose.
pub const FINGER: &[Skit] = &[
    (1.6, &[Do(Act::Sniff, 1.8), Do(Act::Rub, 3.0)]),
    (1.0, &[Do(Act::Sniff, 1.6), Do(Act::Blep, 3.0)]),
    (0.8, &[Do(Act::Sniff, 1.4), Do(Act::Five, 2.0), Do(Act::Wink, 2.2)]),
    (0.5, &[Do(Act::Sniff, 1.8), Do(Act::Sneeze, 1.7), Do(Act::Tilt, 2.0)]),
];
/// The pointer went round and round it.
pub const GIDDY: &[Skit] = &[(1.6, &[Do(Act::Spin, 2.6), Do(Act::Flat, 3.0), Do(Act::Shake, 1.3)]), (0.8, &[Do(Act::Spin, 2.2), Do(Act::Flat, 2.4), Do(Act::Blep, 2.6)])];
/// Carried for a while, gently, and put down.
pub const CUDDLED: &[Skit] = &[(1.4, &[Do(Act::Rub, 3.0), Do(Act::Blink, 3.0)]), (1.0, &[Do(Act::Plead, 3.6), Do(Act::Sit, 3.0)]), (0.8, &[Do(Act::Knead, 3.6), Do(Act::Loaf, 9.0)])];
/// Thrown up high, and once round on the way.
pub const ACROBAT: &[Skit] = &[(1.4, &[Do(Act::Bow, 2.7)]), (1.0, &[Do(Act::Proud, 2.8), Do(Act::Wink, 2.0)]), (0.8, &[Do(Act::Cheer, 1.8), Do(Act::Beg, 2.4)])];
/// You have been sitting there for an hour. It shows you what to do.
pub const PAUSE: &[Skit] = &[(1.4, &[Do(Act::Tap, 4.7), Do(Act::Stretch, 2.2), Do(Act::Beckon, 2.6)]), (1.0, &[Do(Act::Yawn, 2.1), Do(Act::Stretch, 2.2), Do(Act::Plead, 3.6)])];
/// Put down, or let fall.
pub const DROPPED: &[Skit] = &[
    (2.0, &[Do(Act::Shake, 1.3), Do(Act::Sit, 3.0)]),
    (1.4, &[Do(Act::Sit, 0.6), Do(Act::Groom, 3.0)]),
    (1.0, &[Do(Act::LookBack, 1.4), Do(Act::Bib, 2.6)]),
    (0.8, &[Do(Act::Arch, 1.4), Do(Act::Sit, 3.0)]),
    (0.8, &[Do(Act::Cheer, 1.5)]),
];
/// You are back.
pub const HELLO: &[Skit] = &[
    (1.5, &[Do(Act::Yawn, 2.0), Do(Act::Stretch, 2.2), Do(Act::Wave, 1.8)]),
    (1.2, &[Do(Act::Stretch, 2.0), Do(Act::Beckon, 2.4), Do(Act::Meow, 1.5)]),
    (1.0, &[Do(Act::Shake, 1.3), Do(Act::Cheer, 1.8), Do(Act::Rub, 2.6)]),
];
/// Something rushed past it.
pub const FRIGHT: &[Skit] = &[
    (2.0, &[Do(Act::Startle, 1.0), Do(Act::Tilt, 2.4)]),
    (1.2, &[Do(Act::Startle, 0.9), Do(Act::Arch, 1.6), Do(Act::Hiss, 1.0), Do(Act::Groom, 2.6)]),
    (1.0, &[Do(Act::Startle, 0.8), Go(-80.0, Gait::Run), Do(Act::Crouch, 1.2), Do(Act::Sniff, 2.0)]),
    (1.4, &[Do(Act::Startle, 0.9), Do(Act::Crab, 2.4), Do(Act::Fluff, 2.0), Do(Act::Bib, 2.8)]),
];
/// Stroked from the tail to the head. Now all of that has to be put in order again.
pub const RUFFLED: &[Skit] = &[
    (1.6, &[Do(Act::Fluff, 3.0), Do(Act::Shake, 1.3), Do(Act::Flank, 3.4)]),
    (1.0, &[Do(Act::Arch, 1.4), Do(Act::Hiss, 1.0), Do(Act::Bib, 3.0)]),
    (0.8, &[Do(Act::Fluff, 2.4), Do(Act::Tap, 2.4), Do(Act::Groom, 3.0)]),
];
/// Rubbed so quickly that it crackles.
pub const CHARGED: &[Skit] = &[(1.4, &[Do(Act::Fluff, 4.4), Do(Act::Sneeze, 1.7), Do(Act::Shake, 1.3)]), (1.0, &[Do(Act::Fluff, 3.4), Do(Act::Blep, 2.4), Do(Act::Shake, 1.3)])];

/// It fell down all by itself.
pub const SMASHED: &[Skit] = &[
    (1.4, &[Do(Act::Startle, 0.8), Do(Act::LookBack, 1.6), Do(Act::Groom, 3.0)]),
    (1.2, &[Do(Act::Startle, 0.8), Go(-150.0, Gait::Run), Turn, Do(Act::Crouch, 1.6), Do(Act::Meerkat, 2.4)]),
    (1.0, &[Do(Act::Startle, 0.8), Do(Act::Sniff, 2.0), Do(Act::Tilt, 2.0), Do(Act::Proud, 3.0)]),
    (1.0, &[Do(Act::Startle, 0.8), Do(Act::Sit, 0.8), Do(Act::Sing, 4.0)]),
    (0.8, &[Do(Act::Startle, 0.8), Do(Act::Plead, 3.4), Do(Act::Blink, 3.0)]),
];
/// Seen with a paw on the glass.
pub const INNOCENT: &[Skit] =
    &[(1.4, &[Do(Act::Startle, 0.7), Do(Act::Groom, 3.0)]), (1.0, &[Do(Act::Startle, 0.7), Do(Act::Plead, 3.4)]), (1.0, &[Do(Act::Sit, 0.8), Do(Act::Sing, 3.6)]), (0.7, &[Do(Act::Sulk, 4.0)])];

// Toys.
/// It has got it.
pub const CAUGHT: &[Skit] =
    &[(2.0, &[Do(Act::Pounce, 1.3)]), (1.6, &[Do(Act::Kick, 2.4)]), (1.2, &[Do(Act::Box, 1.4)]), (0.8, &[Do(Act::Pounce, 1.2), Do(Act::Kick, 1.8)]), (0.6, &[Do(Act::Sniff, 1.4), Do(Act::Tilt, 1.6)])];
/// It had it. Now there is nothing between its paws.
pub const FUMBLED: &[Skit] = &[
    (1.4, &[Do(Act::Startle, 0.4), Turn, Do(Act::Crouch, 0.4)]),
    (1.2, &[Do(Act::Sniff, 0.5), Do(Act::Tilt, 0.6)]),
    (1.0, &[Do(Act::LookBack, 0.8)]),
    (1.0, &[Do(Act::Spin, 1.3)]),
    (0.7, &[Do(Act::Box, 0.6), Do(Act::Tilt, 0.5)]),
];
/// A cucumber! It has just come down from its leap, away from that thing.
pub const SPOOKED: &[Skit] = &[
    (1.4, &[Shun, Go(130.0, Gait::Run), Eye, Do(Act::Arch, 1.6), Do(Act::Hiss, 1.0), Do(Act::Crouch, 1.0)]),
    (1.2, &[Shun, Go(90.0, Gait::Run), Eye, Do(Act::Hiss, 1.0), Do(Act::Meerkat, 2.0), Do(Act::Tilt, 1.6)]),
    (1.0, &[Shun, Go(150.0, Gait::Run), Eye, Do(Act::Crouch, 1.6), Do(Act::LookUp, 0.8), Do(Act::Crouch, 1.0)]),
    (0.8, &[Eye, Do(Act::Arch, 2.2), Do(Act::Hiss, 1.0)]),
];
/// Only a vegetable after all. It knew that from the start.
pub const UNIMPRESSED: &[Skit] = &[
    (1.4, &[Do(Act::Proud, 3.0), Do(Act::Groom, 3.0)]),
    (1.0, &[Do(Act::Sniff, 1.6), Do(Act::Dig, 2.4), Do(Act::Proud, 2.6)]),
    (0.8, &[Do(Act::Shake, 1.3), Do(Act::LookBack, 1.6), Do(Act::Sulk, 4.0)]),
];
/// The game is over.
pub const PLAYED: &[Skit] =
    &[(1.5, &[Do(Act::Sprawl, 8.0)]), (1.2, &[Do(Act::Proud, 3.0), Do(Act::Groom, 3.6)]), (1.0, &[Do(Act::Flop, 3.0), Do(Act::Side, 8.0)]), (0.7, &[Do(Act::Dance, 2.8), Do(Act::Sit, 4.0)])];
pub const FED: &[Skit] = &[
    (1.6, &[Do(Act::Purr, 2.4), Do(Act::Wash, 3.6), Do(Act::Loaf, 12.0)]),
    (1.0, &[Do(Act::Purr, 2.0), Do(Act::Beg, 3.0), Do(Act::Meow, 1.5)]),
    (0.9, &[Do(Act::Bib, 2.6), Do(Act::Flop, 2.8), Do(Act::Belly, 5.0)]),
    (0.4, &[Do(Act::Hiccup, 4.6), Do(Act::Purr, 2.4)]),
];
/// The dot of light has gone, or the feather hangs still.
pub const LOST: &[Skit] = &[
    (1.5, &[Do(Act::Sniff, 2.0), Do(Act::Tilt, 2.4)]),
    (1.0, &[Do(Act::LookBack, 1.6), Do(Act::Meerkat, 3.6)]),
    (0.8, &[Do(Act::Dig, 1.8), Do(Act::Tilt, 2.0)]),
    (0.8, &[Do(Act::Meow, 1.5), Do(Act::Sulk, 4.0)]),
];

// Somebody drops by.
/// It got away.
pub const ESCAPED: &[Skit] = &[
    (1.6, &[Do(Act::Sniff, 2.0), Do(Act::Dig, 1.8), Do(Act::Tilt, 2.4)]),
    (1.2, &[Do(Act::Meerkat, 3.4), Do(Act::Sulk, 4.0)]),
    (1.0, &[Do(Act::LookBack, 1.4), Do(Act::Groom, 3.0), Do(Act::Proud, 2.6)]),
    (0.7, &[Do(Act::Sprawl, 6.0)]),
];
/// It let go of it, and is not sure whether it meant to.
pub const LETGO: &[Skit] = &[(1.4, &[Do(Act::Tilt, 2.4), Do(Act::Proud, 3.4)]), (1.0, &[Do(Act::Startle, 0.9), Do(Act::Sniff, 2.0), Do(Act::Dance, 2.6)])];
pub const FLEWOFF: &[Skit] = &[
    (1.6, &[Do(Act::LookUp, 2.0), Do(Act::Chatter, 2.6), Do(Act::Sit, 3.0)]),
    (1.0, &[Do(Act::LookUp, 2.6), Do(Act::Sulk, 4.0)]),
    (0.8, &[Do(Act::LookUp, 1.6), Do(Act::Meow, 1.5), Do(Act::Bib, 2.6)]),
];
/// It sat on its nose.
pub const TICKLED: &[Skit] = &[(1.0, &[Do(Act::Sneeze, 1.7), Do(Act::Shake, 1.3), Do(Act::LookUp, 2.4)]), (0.6, &[Do(Act::Sneeze, 1.7), Do(Act::Wash, 3.0)])];

/// It keeps away from that one, and does not let it out of its sight.
pub const DAUNTED: &[Skit] = &[(1.2, &[Do(Act::Crouch, 1.6)]), (1.0, &[Do(Act::Arch, 1.2), Do(Act::Crouch, 1.0)]), (0.8, &[Do(Act::Hiss, 1.0), Do(Act::Crouch, 1.0)])];
/// Gone. It was never afraid.
pub const RELIEVED: &[Skit] =
    &[(1.4, &[Do(Act::Listen, 1.6), Do(Act::Shake, 1.3), Do(Act::Proud, 3.0)]), (1.0, &[Do(Act::LookBack, 1.6), Do(Act::Groom, 3.0)]), (0.8, &[Do(Act::SideEye, 4.4), Do(Act::Tail, 3.0)])];
/// Nose to nose with a mouse.
pub const MATES: &[Skit] = &[(1.4, &[Do(Act::Sniff, 1.6), Do(Act::Blink, 3.2)]), (1.0, &[Do(Act::Sniff, 1.2), Do(Act::Rub, 3.0)]), (0.8, &[Do(Act::Tilt, 2.0), Do(Act::Blink, 3.2)])];
/// It is not here yet.
pub const EXPECTS: &[Skit] = &[(1.0, &[Do(Act::Tilt, 1.4)]), (1.0, &[Do(Act::Listen, 1.2)])];
pub const FAREWELL: &[Skit] = &[(1.4, &[Do(Act::Wave, 2.4), Do(Act::Sit, 4.0)]), (1.0, &[Do(Act::Meow, 1.5), Do(Act::Blink, 3.2)]), (0.8, &[Do(Act::Knead, 3.0), Do(Act::Loaf, 9.0)])];
/// How beautiful it is.
pub const SPELLBOUND: &[Skit] = &[(1.4, &[Do(Act::LookUp, 3.0)]), (1.0, &[Do(Act::Sit, 1.4), Do(Act::Tilt, 2.4)]), (0.8, &[Do(Act::Plead, 2.6), Do(Act::LookUp, 1.6)])];
/// Round and round after it, until everything goes round.
pub const WHIRLED: &[Skit] = &[
    (1.4, &[Do(Act::LookUp, 0.8), Do(Act::Catch, 4.6), Do(Act::Spin, 4.6), Do(Act::Flat, 2.0), Do(Act::Shake, 1.3)]),
    (1.0, &[Do(Act::Spin, 4.6), Do(Act::Flat, 2.2), Do(Act::Catch, 4.6), Do(Act::Tilt, 1.6)]),
];
pub const GIDDY_YET: &[Skit] = &[(1.2, &[Do(Act::Flop, 2.4), Do(Act::Blep, 4.0)]), (1.0, &[Do(Act::Shake, 1.3), Do(Act::Huh, 3.0)]), (0.8, &[Do(Act::Sprawl, 7.0)])];
/// A small light in the dark.
pub const DREAMY: &[Skit] = &[(1.4, &[Do(Act::Sphinx, 3.6)]), (1.2, &[Do(Act::Chin, 4.6)]), (0.9, &[Do(Act::Yawn, 2.1), Do(Act::Chin, 3.4)])];
pub const DROWSY: &[Skit] = &[(1.2, &[Do(Act::Yawn, 2.1), Do(Act::Loaf, 14.0)]), (1.0, &[Do(Act::Nod, 8.4)]), (0.8, &[Do(Act::Blink, 3.2), Do(Act::Chin, 12.0)])];
/// The light dances. So does the cat.
pub const JIG: &[Skit] =
    &[(1.2, &[Do(Act::Vibe, 3.8), Do(Act::Happy, 4.5)]), (1.0, &[Do(Act::Dance, 3.6), Do(Act::Circle, 3.0)]), (0.8, &[Do(Act::Happy, 3.0), Do(Act::Flip, 1.85), Do(Act::Vibe, 3.8)])];
pub const APPLAUSE: &[Skit] = &[(1.4, &[Do(Act::Bow, 2.8), Do(Act::Sit, 4.0)]), (1.0, &[Do(Act::Cheer, 1.8), Do(Act::Proud, 3.0)]), (0.8, &[Do(Act::Wave, 2.4), Do(Act::Proud, 2.6)])];
/// A bird! It stays where it is, but it cannot keep quiet about it.
pub const EXCITED: &[Skit] = &[(1.6, &[Do(Act::Chatter, 2.6), Do(Act::Crouch, 1.4)]), (1.0, &[Do(Act::Chatter, 3.4), Do(Act::Tilt, 1.6)]), (0.8, &[Do(Act::Tap, 2.3), Do(Act::Chatter, 2.6)])];
/// For two voices.
pub const DUET: &[Skit] = &[(1.4, &[Do(Act::Listen, 1.8), Do(Act::Sing, 4.4)]), (1.0, &[Do(Act::Vibe, 3.8), Do(Act::Sing, 4.4)]), (0.7, &[Do(Act::Tilt, 1.8), Do(Act::Meow, 1.5)])];
/// These things burst!
pub const UNEASY: &[Skit] = &[(1.2, &[Do(Act::LookUp, 1.6)]), (1.0, &[Do(Act::Crouch, 1.6)])];
pub const BANG: &[Skit] = &[(1.2, &[Do(Act::Startle, 0.9), Do(Act::Crouch, 1.0)]), (1.0, &[Do(Act::Startle, 0.9), Do(Act::Arch, 1.2)]), (0.6, &[Do(Act::Shock, 1.4)])];
/// One has burst on its nose.
pub const SOAPY: &[Skit] = &[(1.4, &[Do(Act::Sneeze, 1.7)]), (1.0, &[Do(Act::Blep, 1.6)]), (0.8, &[Do(Act::Shake, 1.3)])];
pub const SOAKED: &[Skit] = &[(1.2, &[Do(Act::Wash, 3.6), Do(Act::Proud, 2.4)]), (1.0, &[Do(Act::Blep, 4.0), Do(Act::Sit, 3.0)]), (0.8, &[Do(Act::Hiccup, 3.4), Do(Act::Tilt, 2.0)])];

/// This toy again? It has had enough of it for now.
pub const TIRED_OF: &[Skit] = &[
    (1.6, &[Do(Act::Sniff, 1.6), Away, Go(70.0, Gait::Walk), Do(Act::Wash, 3.6)]),
    (1.2, &[Do(Act::Yawn, 2.1), Do(Act::Loaf, 6.0)]),
    (1.0, &[Do(Act::Tap, 1.6), Do(Act::Blink, 2.6), Do(Act::Groom, 3.4)]),
    (0.7, &[Do(Act::SideEye, 4.4), Do(Act::Sit, 2.0)]),
];
/// It only looks where that came from.
pub const UNMOVED: &[Skit] = &[
    (1.4, &[Do(Act::Tilt, 1.6), Do(Act::Blink, 2.4), Do(Act::Loaf, 5.0)]),
    (1.1, &[Do(Act::Yawn, 2.1), Do(Act::Chin, 5.0)]),
    (0.9, &[Do(Act::SideEye, 4.4), Do(Act::Sit, 2.0)]),
    (0.8, &[Do(Act::Wash, 3.6), Do(Act::Sit, 2.0)]),
];
/// It plays on, but lying down.
pub const LAZES: &[Skit] = &[(1.4, &[Do(Act::Sphinx, 1.6), Do(Act::Tail, 2.4)]), (1.2, &[Do(Act::Side, 4.0)]), (0.8, &[Do(Act::Groom, 2.8)]), (0.6, &[Do(Act::Yawn, 2.1), Do(Act::Sit, 1.2)])];
/// Not that hand again.
pub const FLINCHES: &[Skit] =
    &[(1.4, &[Do(Act::Crouch, 0.4), Away, Go(150.0, Gait::Run), You, Do(Act::Crouch, 2.4), Do(Act::Sit, 3.0)]), (1.0, &[Away, Go(120.0, Gait::Trot), You, Do(Act::Listen, 2.4), Do(Act::Loaf, 5.0)])];
/// Up and down the bar, for no reason at all.
pub const ZOOMIES: &[Skit] = &[
    (1.4, &[Do(Act::Crouch, 0.8), Go(380.0, Gait::Run), Do(Act::Skid, 0.9), Turn, Go(420.0, Gait::Run), Do(Act::Skid, 0.9), Turn, Go(260.0, Gait::Run), Do(Act::Flop, 3.0)]),
    (1.0, &[Do(Act::Startle, 0.8), Go(460.0, Gait::Run), Leap, Turn, Go(340.0, Gait::Run), Do(Act::Skid, 0.9), Do(Act::Listen, 2.0)]),
];
/// It asks you for something. What that is says the picture over its head.
pub const BEGS: &[Skit] = &[
    (1.4, &[Do(Act::Meow, 1.6), Do(Act::Plead, 4.0), Do(Act::Meow, 1.6), Do(Act::Sit, 4.0)]),
    (1.0, &[Do(Act::Plead, 3.6), Do(Act::Tilt, 2.4), Do(Act::Meow, 1.6), Do(Act::Sit, 4.0)]),
    (0.8, &[Do(Act::Sit, 1.6), Do(Act::Meow, 1.6), Do(Act::Beckon, 2.6), Do(Act::Plead, 4.0)]),
];
/// In vain.
pub const GIVES_UP: &[Skit] = &[(1.0, &[Do(Act::Chin, 5.0), Do(Act::Sleep, 60.0)]), (0.8, &[Do(Act::Loaf, 6.0), Do(Act::Sleep, 60.0)])];
/// The bowl is empty, and it is not.
pub const SATED: &[Skit] = &[
    (1.6, &[Do(Act::Blink, 3.0), Do(Act::Wash, 4.6), Do(Act::Loaf, 9.0)]),
    (1.2, &[Do(Act::Blep, 2.4), Do(Act::Bib, 3.6), Do(Act::Sleep, 40.0)]),
    (1.0, &[Do(Act::Proud, 2.6), Do(Act::Wash, 4.6), Do(Act::Stretch, 2.2), Do(Act::Loaf, 8.0)]),
];
/// The rest is for later.
pub const LEAVES: &[Skit] = &[(1.4, &[Do(Act::Blep, 2.0), Do(Act::Wash, 4.0), Do(Act::Sit, 5.0)]), (1.0, &[Do(Act::Blink, 2.6), Away, Go(70.0, Gait::Walk), Do(Act::Groom, 4.0)])];
/// It has put a coin down for you.
pub const BRINGS: &[Skit] = &[
    (1.4, &[Do(Act::Sit, 1.2), Do(Act::Plead, 3.4), Do(Act::Meow, 1.6), Do(Act::Sit, 3.0)]),
    (1.0, &[Do(Act::Proud, 2.0), Do(Act::Meow, 1.6), Do(Act::Blink, 3.0)]),
    (0.8, &[Do(Act::Sit, 1.2), Do(Act::Meow, 1.6), Do(Act::Beckon, 2.6), Do(Act::Sit, 3.0)]),
];
/// It bites the hand, because it likes it. And licks it.
pub const NIPS: &[Skit] =
    &[(1.4, &[You, Do(Act::Swipe, 0.7), Do(Act::Kick, 1.4), Do(Act::Groom, 2.6), Do(Act::Blink, 3.0)]), (1.0, &[You, Do(Act::Swipe, 0.7), Do(Act::Wash, 2.6), Do(Act::Shy, 2.4)])];
/// And that one was meant.
pub const BITES: &[Skit] = &[
    (1.4, &[You, Do(Act::Hiss, 1.2), Do(Act::Swipe, 0.8), Away, Go(210.0, Gait::Run), Do(Act::Sulk, 9.0)]),
    (1.0, &[You, Do(Act::Swipe, 0.8), Do(Act::Hiss, 1.4), Away, Go(170.0, Gait::Run), Do(Act::Sulk, 9.0)]),
];

/// What a breed does that others rarely do. The house cat has a character for some of its coats, too. See `habits`.
/// The menu over it is open. It waits there, right where it is.
pub const WAITING: &[Skit] = &[
    (2.4, &[Do(Act::Sit, 5.0)]),
    (1.6, &[Do(Act::LookUp, 2.6), Do(Act::Sit, 2.0)]),
    (1.4, &[Do(Act::Blink, 3.0)]),
    (1.2, &[Do(Act::Tilt, 2.4), Do(Act::Listen, 2.0)]),
    (1.2, &[Do(Act::Wash, 3.4), Do(Act::Sit, 2.0)]),
    (1.0, &[Do(Act::Groom, 3.4)]),
    (0.8, &[Do(Act::Yawn, 2.1), Do(Act::Sit, 2.0)]),
    (0.8, &[Do(Act::Tail, 3.4)]),
    (0.8, &[Do(Act::Wave, 1.9)]),
    (0.7, &[Do(Act::Scratch, 2.4), Do(Act::Shake, 1.3)]),
    (0.7, &[Do(Act::Knead, 4.0)]),
    (0.6, &[Do(Act::Blep, 5.0)]),
    (0.6, &[Do(Act::Loaf, 8.0)]),
    (0.5, &[Do(Act::Meow, 1.5), Do(Act::Sit, 2.0)]),
    (0.5, &[Do(Act::Beckon, 2.4)]),
];
/// Acts that go somewhere, or leap.
pub fn goes(a: Act) -> bool {
    let steps = Gait::ALL.iter().any(|g| g.act() == a);
    steps || matches!(a, Act::Skid | Act::Jump | Act::Fall | Act::Climb | Act::Pounce | Act::Catch | Act::Crab | Act::Circle | Act::Spin | Act::Flip)
}
/// How it is while you stroke it: as it was, as far as one can enjoy anything like that. `None`: it sits down for it.
pub fn basks(a: Act) -> Option<Act> {
    Some(match a {
        Act::Sit | Act::Stand | Act::Loaf | Act::Sleep | Act::Dream | Act::Upside | Act::Sphinx | Act::Chin | Act::Side | Act::Sprawl | Act::Belly | Act::Flop => a,
        // Still on its paws, whatever it was about to do.
        Act::Meow | Act::LookBack | Act::Sniff | Act::Rub | Act::Knead | Act::Land => Act::Stand,
        // The rest of what it does while it sits.
        Act::Blink | Act::Tilt | Act::Listen | Act::LookUp | Act::Proud | Act::Blep | Act::Yawn | Act::Wash | Act::Bib | Act::Flank | Act::Groom | Act::Wink | Act::Polite | Act::Nod | Act::Tap => Act::Sit,
        _ => return None,
    })
}
/// Which of `QUIRKS` this cat has.
pub fn habits(who: Who) -> usize {
    let breed = BREEDS[who.0 % BREEDS.len()].id;
    let own = format!("{breed} {}", crate::breed::of(who).id);
    let at = |id: &str| QUIRKS.iter().position(|q| q.0 == id);
    at(&own).or_else(|| at(breed)).unwrap_or(0)
}

pub const QUIRKS: [(&str, &[Skit]); 23] = [
    // Out of the dark, and back into it.
    ("moggy black", &[(1.0, &[Go(120.0, Gait::Sneak), Do(Act::Pounce, 1.6), Do(Act::Blink, 3.0)]), (1.0, &[Do(Act::Arch, 2.4), Do(Act::LookBack, 1.6), Go(80.0, Gait::Sneak)])]),
    // One brain cell, and it is busy.
    (
        "moggy orange",
        &[
            (1.0, &[Go(150.0, Gait::Run), Do(Act::Flop, 2.4), Do(Act::Hiccup, 3.4), Do(Act::Tilt, 2.6)]),
            (1.0, &[Do(Act::Spin, 4.6), Do(Act::Sprawl, 6.0)]),
            (0.8, &[Do(Act::Beg, 3.0), Do(Act::Meow, 1.5), Do(Act::Beg, 2.4)]),
            (1.0, &[Do(Act::Blep, 12.0)]),
        ],
    ),
    // Always dressed for dinner.
    ("moggy tuxedo", &[(1.0, &[Do(Act::Bib, 3.6), Do(Act::Proud, 4.0)]), (1.0, &[Go(110.0, Gait::Trot), Turn, Go(110.0, Gait::Trot), Do(Act::Beckon, 2.4)])]),
    // Brings luck, and knows it.
    ("moggy calico", &[(1.4, &[Do(Act::Beckon, 5.0), Do(Act::Blink, 3.0)]), (0.8, &[Do(Act::Hiss, 1.2), Do(Act::Proud, 3.4)])]),
    // Has something to say.
    (
        "siamese",
        &[
            (1.4, &[Do(Act::Meow, 1.5), Do(Act::Listen, 2.0), Do(Act::Meow, 1.5), Do(Act::Tilt, 2.0), Do(Act::Meow, 1.5)]),
            (0.8, &[Do(Act::Chatter, 3.4), Do(Act::Meow, 1.5)]),
            (1.0, &[Do(Act::Sing, 6.0), Do(Act::Listen, 2.0)]),
        ],
    ),
    // Does not hurry.
    ("british", &[(1.4, &[Do(Act::Loaf, 40.0)]), (1.0, &[Do(Act::Proud, 6.0), Do(Act::Nod, 8.4), Do(Act::Loaf, 24.0)])]),
    // Sits like nobody else, and sleeps on its back.
    ("fold", &[(1.2, &[Do(Act::Flop, 2.4), Do(Act::Belly, 8.0), Do(Act::Upside, 24.0)]), (0.8, &[Do(Act::Beg, 4.6), Do(Act::Blink, 3.0)])]),
    // Stands up to see something, too.
    ("munchkin", &[(1.2, &[Do(Act::Meerkat, 5.0), Do(Act::Tilt, 2.4)]), (1.0, &[Go(110.0, Gait::Hop), Do(Act::Cheer, 1.8), Do(Act::Roll, 2.0)])]),
    // The coat comes first.
    ("persian", &[(1.2, &[Do(Act::Groom, 3.0), Do(Act::Flank, 4.0), Do(Act::Bib, 3.0), Do(Act::Proud, 4.0)]), (0.8, &[Do(Act::Sulk, 6.0), Do(Act::Sphinx, 14.0)])]),
    // Large, and friends with everybody.
    ("mainecoon", &[(1.2, &[Do(Act::Rub, 4.0), Do(Act::Five, 2.0), Do(Act::Blink, 3.0)]), (0.8, &[Do(Act::Sphinx, 20.0), Do(Act::Shake, 1.3), Do(Act::Flank, 3.0)])]),
    // Cannot sit still.
    (
        "bengal",
        &[
            (1.2, &[Go(160.0, Gait::Run), Do(Act::Pounce, 1.5), Turn, Go(160.0, Gait::Run), Do(Act::Box, 2.0)]),
            (1.0, &[Do(Act::Crouch, 1.2), Go(90.0, Gait::Sneak), Do(Act::Pounce, 1.6), Do(Act::Kick, 2.4)]),
        ],
    ),
    // Looks for warmth.
    ("sphynx", &[(1.2, &[Do(Act::Knead, 4.0), Do(Act::Shy, 4.0), Do(Act::Loaf, 16.0)]), (0.8, &[Do(Act::Sneeze, 1.7), Do(Act::Rub, 4.0)]), (1.2, &[Do(Act::Shiver, 3.6), Do(Act::Loaf, 14.0)])]),
    // Grew up on the street, and has not forgotten how to hunt.
    (
        "moggy",
        &[
            (1.2, &[Do(Act::Listen, 2.4), Go(90.0, Gait::Sneak), Do(Act::Crouch, 1.0), Do(Act::Pounce, 1.6), Do(Act::Eat, 2.4)]),
            (1.0, &[Do(Act::Side, 14.0), Do(Act::Scratch, 3.0), Do(Act::Yawn, 2.1)]),
        ],
    ),
    // Reserved. It has a look first.
    ("russian", &[(1.2, &[Do(Act::Shy, 4.0), Do(Act::Peek, 2.0), Do(Act::Blink, 3.0)]), (1.0, &[Do(Act::SideEye, 4.4), Go(80.0, Gait::Walk), Do(Act::Sphinx, 14.0)])]),
    // Goes limp wherever it is.
    ("ragdoll", &[(1.6, &[Do(Act::Flop, 2.6), Do(Act::Sprawl, 14.0)]), (1.0, &[Do(Act::Rub, 4.0), Do(Act::Flop, 2.6), Do(Act::Belly, 7.0)])]),
    // Round, and mostly interested in dinner.
    ("british golden", &[(1.2, &[Do(Act::Plead, 4.6), Do(Act::Eat, 3.0), Do(Act::Loaf, 20.0)]), (1.0, &[Do(Act::Knead, 4.0), Do(Act::Chin, 14.0)])]),
    // The cat that likes to swim.
    ("van", &[(1.2, &[Do(Act::Drink, 4.0), Do(Act::Swipe, 0.9), Do(Act::Shake, 1.3)]), (1.0, &[Go(100.0, Gait::Trot), Do(Act::Dig, 2.4), Do(Act::Shake, 1.3), Do(Act::Proud, 3.0)])]),
    // Has to know everything.
    ("abyssinian", &[(1.2, &[Go(70.0, Gait::Trot), Do(Act::Sniff, 2.4), Do(Act::LookUp, 2.4), Turn, Go(120.0, Gait::Run)]), (1.0, &[Do(Act::Catch, 4.6), Do(Act::Listen, 2.0), Do(Act::Tilt, 2.4)])]),
    // An elf with nothing but nonsense in its head.
    ("devon", &[(1.2, &[Do(Act::Peek, 2.4), Go(90.0, Gait::Hop), Do(Act::Roll, 2.0), Do(Act::Wink, 2.0)]), (1.0, &[Do(Act::Vibe, 4.6), Do(Act::Flip, 1.85), Do(Act::Blep, 5.0)])]),
    // Raises a paw, and hops like a rabbit.
    ("bobtail", &[(1.2, &[Do(Act::Beckon, 4.0), Go(110.0, Gait::Hop), Do(Act::Beckon, 2.4)]), (1.0, &[Do(Act::LookBack, 1.8), Do(Act::Spin, 4.6), Do(Act::Huh, 3.0)])]),
    // Has a temper, and shows it.
    ("moggy tortie", &[(1.2, &[Do(Act::Hiss, 1.2), Do(Act::Swipe, 0.9), Do(Act::Sulk, 5.0)]), (1.0, &[Do(Act::Tap, 4.6), Do(Act::Grumpy, 5.0), Do(Act::Rub, 3.0)])]),
    // Never quite grows up.
    ("curl", &[(1.2, &[Do(Act::Bat, 4.6), Do(Act::Roll, 2.0), Do(Act::Happy, 3.0)]), (1.0, &[Do(Act::Nudge, 2.7), Do(Act::Polite, 4.0), Do(Act::Purr, 3.0)])]),
    // It leaps for joy, it thumps when it does not like something, it combs its ears, and it falls over when it is happy.
    (
        "rabbit",
        &[
            (1.6, &[Go(150.0, Gait::Hop), Do(Act::Flip, 2.1), Turn, Go(170.0, Gait::Run), Do(Act::Flip, 2.1), Do(Act::Flop, 3.0)]),
            (1.2, &[Do(Act::Meerkat, 3.4), Do(Act::Tap, 2.4), Do(Act::Listen, 2.4)]),
            (1.4, &[Do(Act::Wash, 2.6), Do(Act::Tail, 6.8), Do(Act::Loaf, 12.0)]),
            (1.0, &[Go(70.0, Gait::Walk), Do(Act::Sniff, 1.8), Go(90.0, Gait::Trot), Do(Act::Dig, 2.4), Do(Act::Meerkat, 3.0)]),
        ],
    ),
];

/// It is busy with its fur.
#[cfg(test)]
pub fn washes(a: Act) -> bool {
    matches!(a, Act::Groom | Act::Wash | Act::Bib | Act::Flank | Act::Leg | Act::Tail)
}
/// Too much for a cat that likes its peace.
pub fn wild(steps: &[Step]) -> bool {
    steps.iter().any(|s| {
        matches!(s, Go(_, Gait::Run | Gait::Hop) | Do(Act::Spin | Act::Box | Act::Pounce | Act::Roll | Act::Dance | Act::Kick | Act::Flip | Act::Crab | Act::Skid | Act::Oiia | Act::Happy, _))
    })
}

#[cfg(test)]
pub const EVERY: &[&[Skit]] = &[
    IDLE,
    MEMES,
    SOLO,
    CLEAN,
    BED,
    WAKE,
    OUT,
    BELOW,
    EDGE,
    HIDE,
    GONE,
    TADA,
    FOUND,
    POST,
    PANE,
    CHEST,
    BOB,
    SILL,
    SHELF,
    ROD,
    RUMMAGE,
    CARTON,
    CLOSET,
    POUF,
    DOLL,
    BALL,
    BRINGS,
    POKED,
    SHAKEN,
    OFFENDED,
    FURIOUS,
    WORN,
    RESTING,
    SULKING,
    SNAPS,
    TOUCHY,
    TOO_TIRED,
    MISSING,
    PESTERED,
    ROUSED,
    PETTED,
    DROPPED,
    HELLO,
    FRIGHT,
    CAUGHT,
    FUMBLED,
    SPOOKED,
    UNIMPRESSED,
    PLAYED,
    FED,
    LOST,
    ESCAPED,
    LETGO,
    FLEWOFF,
    TICKLED,
    DAUNTED,
    RELIEVED,
    MATES,
    EXPECTS,
    FAREWELL,
    SPELLBOUND,
    WHIRLED,
    GIDDY_YET,
    DREAMY,
    DROWSY,
    JIG,
    APPLAUSE,
    EXCITED,
    DUET,
    UNEASY,
    BANG,
    SOAPY,
    SOAKED,
    TRICKS,
    ENOUGH,
    TRAP,
    BRUSHED,
    FINGER,
    WAITING,
    GIDDY,
    CUDDLED,
    ACROBAT,
    PAUSE,
    RUFFLED,
    CHARGED,
    SMASHED,
    INNOCENT,
    TIRED_OF,
    UNMOVED,
    LAZES,
    FLINCHES,
    ZOOMIES,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breed::everyone;

    #[test]
    fn every_act_has_its_place() {
        let mut seen: Vec<Act> = Gait::ALL.iter().map(|g| g.act()).collect();
        for (often, steps) in EVERY.iter().copied().chain(QUIRKS.iter().map(|q| q.1)).flat_map(|s| s.iter()) {
            assert!(*often > 0.0 && !steps.is_empty());
            seen.extend(steps.iter().filter_map(|s| if let Do(a, _) | At(_, a, _) = s { Some(*a) } else { None }));
        }
        // These come from falling, being held and jumping.
        seen.extend([Act::Climb, Act::Stand, Act::Jump, Act::Fall, Act::Land, Act::Dangle, Act::Flat, Act::Nudge]);
        for a in Act::ALL {
            assert!(seen.contains(a), "{a:?} never happens");
        }
    }
    #[test]
    fn a_kitten_has_something_else_to_do() {
        let later: Vec<Act> = Act::ALL.iter().copied().filter(|a| as_a_kitten(*a).is_some()).collect();
        for a in &later {
            let b = as_a_kitten(*a).unwrap();
            // Nothing that it cannot do either, and nothing that needs more room.
            assert!(as_a_kitten(b).is_none() && !goes(b), "{a:?} {b:?}");
        }
        assert!(MEMES.iter().all(|m| m.1.iter().any(|s| matches!(s, Do(a, _) if later.contains(a)))));
        assert!((20..Act::ALL.len() / 3).contains(&later.len()), "{}", later.len());
    }
    #[test]
    fn no_two_breeds_are_alike() {
        for (i, a) in QUIRKS.iter().enumerate() {
            assert!(a.1.len() > 1 && QUIRKS[i + 1..].iter().all(|b| a.1 != b.1));
            // Somebody has it.
            assert!(everyone().any(|w| habits(w) == i), "{}", a.0);
        }
        for w in everyone() {
            assert!(QUIRKS[habits(w)].0.starts_with(BREEDS[w.0].id), "{w:?}");
        }
    }
}
