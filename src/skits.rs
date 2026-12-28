//! Little scenes a cat plays: steps that follow one another, and when each of them fits.
use crate::pose::Act;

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
    /// Down in front of the bar, and up on it again.
    Down,
    Up,
    /// Look to the right (1) or to the left (-1).
    Face(f32),
}
use Step::*;

/// How often it is chosen among the others, and what happens.
pub type Skit = (f32, &'static [Step]);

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
    (0.9, &[Do(Act::Spin, 2.6), Do(Act::Sit, 1.4), Do(Act::Tilt, 2.4)]),
    (0.5, &[Do(Act::Spin, 3.2), Do(Act::Flop, 2.6), Do(Act::Belly, 4.0), Do(Act::Shake, 1.3)]),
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
];
/// Washing, from a lick to the whole cat.
pub const CLEAN: &[Skit] = &[
    (2.0, &[Do(Act::Groom, 4.6)]),
    (1.6, &[Do(Act::Groom, 2.4), Do(Act::Wash, 3.6), Do(Act::Groom, 1.8)]),
    (1.2, &[Do(Act::Flank, 4.2)]),
    (1.0, &[Do(Act::Bib, 3.4), Do(Act::Flank, 3.0)]),
    (0.9, &[Do(Act::Leg, 4.8), Do(Act::LookBack, 1.4)]),
    (1.0, &[Do(Act::Scratch, 3.0), Do(Act::Shake, 1.3)]),
    (0.5, &[Do(Act::Groom, 2.2), Do(Act::Wash, 3.0), Do(Act::Bib, 2.6), Do(Act::Flank, 3.0), Do(Act::Leg, 3.6), Do(Act::Shake, 1.3), Do(Act::Proud, 3.0)]),
];
/// To bed, in all the ways there are.
pub const BED: &[Skit] = &[
    (2.0, &[Do(Act::Yawn, 2.1), Do(Act::Loaf, 7.0), Do(Act::Sleep, 48.0)]),
    (1.2, &[Do(Act::Nod, 8.4), Do(Act::Sleep, 50.0)]),
    (1.0, &[Do(Act::Knead, 3.6), Do(Act::Spin, 1.0), Do(Act::Loaf, 4.0), Do(Act::Sleep, 48.0)]),
    (1.0, &[Do(Act::Yawn, 2.1), Do(Act::Side, 7.0), Do(Act::Dream, 42.0)]),
    (0.7, &[Do(Act::Flop, 2.6), Do(Act::Belly, 5.0), Do(Act::Upside, 40.0)]),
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

// What stands in the room.
pub const POST: &[Skit] =
    &[(2.0, &[Face(1.0), Do(Act::Claw, 3.6), Do(Act::Stretch, 2.2)]), (1.0, &[Face(1.0), Do(Act::Sniff, 1.4), Do(Act::Claw, 4.6), Do(Act::Proud, 2.6)]), (1.0, &[Face(1.0), Do(Act::Rub, 3.4)])];
pub const BOWL: &[Skit] = &[
    (2.0, &[Face(1.0), Do(Act::Sniff, 1.4), Do(Act::Eat, 4.2), Do(Act::Wash, 3.0)]),
    (1.4, &[Face(1.0), Do(Act::Drink, 5.0), Do(Act::Bib, 2.2)]),
    (0.8, &[Face(1.0), Do(Act::Sniff, 1.6), Do(Act::Beg, 3.0), Do(Act::Sulk, 5.0)]),
];
pub const PANE: &[Skit] = &[
    (2.0, &[Do(Act::LookUp, 5.0), Do(Act::Chatter, 3.4), Do(Act::LookUp, 4.0)]),
    (1.0, &[Do(Act::LookUp, 4.0), Do(Act::Meerkat, 3.6), Do(Act::Sit, 4.0)]),
    (0.8, &[Do(Act::Flop, 3.0), Do(Act::Side, 14.0)]),
];
pub const CHEST: &[Skit] = &[(1.5, &[Do(Act::Sniff, 2.4), Do(Act::Dig, 2.4), Do(Act::Tilt, 2.4)]), (1.0, &[Do(Act::Sniff, 1.8), Do(Act::Beg, 3.4), Do(Act::Meow, 1.5)])];
/// The ball that hangs from the tree.
pub const BOB: &[Skit] = &[(2.0, &[Face(1.0), Do(Act::Box, 3.0), Do(Act::Tilt, 2.0)]), (1.0, &[Face(1.0), Do(Act::Crouch, 0.8), Do(Act::Box, 2.4), Do(Act::Hiss, 1.0), Do(Act::Box, 1.4)])];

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
];
/// Again and again.
pub const PESTERED: &[Skit] = &[
    (2.0, &[Do(Act::Hiss, 1.4), Do(Act::Sulk, 7.0)]),
    (1.2, &[Do(Act::Arch, 1.8), Go(-90.0, Gait::Run), Do(Act::Sulk, 6.0)]),
    (1.0, &[Do(Act::Box, 1.6), Do(Act::Proud, 2.6)]),
    (0.8, &[Do(Act::Sulk, 8.0)]),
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
];

// Toys.
/// It has got it.
pub const CAUGHT: &[Skit] =
    &[(2.0, &[Do(Act::Pounce, 1.3)]), (1.6, &[Do(Act::Kick, 2.4)]), (1.2, &[Do(Act::Box, 1.4)]), (0.8, &[Do(Act::Pounce, 1.2), Do(Act::Kick, 1.8)]), (0.6, &[Do(Act::Sniff, 1.4), Do(Act::Tilt, 1.6)])];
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

/// What a breed does that others rarely do, in the order of `BREEDS`.
pub const QUIRKS: [(&str, &[Skit]); 12] = [
    // Out of the dark, and back into it.
    ("black", &[(1.0, &[Go(120.0, Gait::Sneak), Do(Act::Pounce, 1.6), Do(Act::Blink, 3.0)]), (1.0, &[Do(Act::Arch, 2.4), Do(Act::LookBack, 1.6), Go(80.0, Gait::Sneak)])]),
    // One brain cell, and it is busy.
    (
        "orange",
        &[
            (1.0, &[Go(150.0, Gait::Run), Do(Act::Flop, 2.4), Do(Act::Hiccup, 3.4), Do(Act::Tilt, 2.6)]),
            (1.0, &[Do(Act::Spin, 4.0), Do(Act::Sprawl, 6.0)]),
            (0.8, &[Do(Act::Beg, 3.0), Do(Act::Meow, 1.5), Do(Act::Beg, 2.4)]),
        ],
    ),
    // Always dressed for dinner.
    ("tuxedo", &[(1.0, &[Do(Act::Bib, 3.6), Do(Act::Proud, 4.0)]), (1.0, &[Go(110.0, Gait::Trot), Turn, Go(110.0, Gait::Trot), Do(Act::Beckon, 2.4)])]),
    // Brings luck, and knows it.
    ("calico", &[(1.4, &[Do(Act::Beckon, 5.0), Do(Act::Blink, 3.0)]), (0.8, &[Do(Act::Hiss, 1.2), Do(Act::Proud, 3.4)])]),
    // Has something to say.
    ("siamese", &[(1.4, &[Do(Act::Meow, 1.5), Do(Act::Listen, 2.0), Do(Act::Meow, 1.5), Do(Act::Tilt, 2.0), Do(Act::Meow, 1.5)]), (0.8, &[Do(Act::Chatter, 3.4), Do(Act::Meow, 1.5)])]),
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
    ("sphynx", &[(1.2, &[Do(Act::Knead, 4.0), Do(Act::Shy, 4.0), Do(Act::Loaf, 16.0)]), (0.8, &[Do(Act::Sneeze, 1.7), Do(Act::Rub, 4.0)])]),
];

/// Too much for a cat that likes its peace.
pub fn wild(steps: &[Step]) -> bool {
    steps.iter().any(|s| matches!(s, Go(_, Gait::Run | Gait::Hop) | Do(Act::Spin | Act::Box | Act::Pounce | Act::Roll | Act::Dance | Act::Kick, _)))
}

#[cfg(test)]
pub const EVERY: &[&[Skit]] =
    &[IDLE, CLEAN, BED, WAKE, OUT, BELOW, EDGE, POST, BOWL, PANE, CHEST, BOB, POKED, PESTERED, ROUSED, PETTED, DROPPED, HELLO, FRIGHT, CAUGHT, PLAYED, FED, LOST, ESCAPED, LETGO, FLEWOFF, TICKLED];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_act_has_its_place() {
        let mut seen: Vec<Act> = Gait::ALL.iter().map(|g| g.act()).collect();
        for (often, steps) in EVERY.iter().copied().chain(QUIRKS.iter().map(|q| q.1)).flat_map(|s| s.iter()) {
            assert!(*often > 0.0 && !steps.is_empty());
            seen.extend(steps.iter().filter_map(|s| if let Do(a, _) = s { Some(*a) } else { None }));
        }
        // These come from falling, being held and jumping.
        seen.extend([Act::Climb, Act::Stand, Act::Jump, Act::Fall, Act::Land, Act::Dangle, Act::Flat]);
        for a in Act::ALL {
            assert!(seen.contains(a), "{a:?} never happens");
        }
    }
    #[test]
    fn no_two_breeds_are_alike() {
        for (i, a) in QUIRKS.iter().enumerate() {
            assert!(a.1.len() > 1 && QUIRKS[i + 1..].iter().all(|b| a.1 != b.1));
            assert_eq!(a.0, crate::breed::BREEDS[i].id);
        }
    }
}
