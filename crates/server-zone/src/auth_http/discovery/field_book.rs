//! Volume 03's field book: what a watcher sees, and how a species behaves.
use sim_core::MobKind;

/// A portrait line and a habit, indexed by `MobKind`.
#[rustfmt::skip]
const SPECIES: [(&str, &str); 17] = [
    ("A hound smells the warmth of fibres tightening. In sunshine an Alpha and a Pup nap with the bell of one resting on the other's ear.",
     "Pursues a cut rope to its far end. It runs down whoever strays from the group."),
    ("The tallest shell sits behind the visor. Each mouth opens at a different pressure and the whole figure can read the draft of a boat.",
     "Enforces yesterday's depth from range, then draws you back along the old waterline."),
    ("A sprout lifts a thorn and a wisp carries the sap light. On a healed branch the lights scatter to different trunks.",
     "Snares the lane you mean to use. Close the distance before the scar lights up."),
    ("A cloister wall has listening pockets where an echo can rest between calls. This one keeps the Ring's lesson.",
     "Stays where it is and repeats you. Step aside between its pulses."),
    ("Wisps feed on the wet edge of a sound. In fog a whole courtyard of them can show a lost walker the way out, one damp footprint at a time.",
     "Keeps its distance and wears your strength away. Turn a corner and make it follow."),
    ("A cut starts a courier chain. A sprout lifts a thorn to call for help.",
     "Holds one patch of ground and tangles whoever crosses it."),
    ("A Briarback brings a bellyful of cool mud to the wound. After rain the big ones lie down in a row and let smaller animals comb burrs from their flanks.",
     "Stands in front of the smaller brood behind a guard of bark. Go round its flank."),
    ("A pup noses the beetles up at dawn, scatters the seeds and licks salt off the hollow.",
     "Runs ahead of its pack and snaps at heels. Separate the runners from the beetle's guard."),
    ("Adults sleep on their backs with a hind foot on a pup so the little ones can't go far in fog.",
     "Hunts the first person to pick up a chalk shell. Keep your back to a friend."),
    ("A chalk shell is a fine place for a seed to spend the night. Beetles cool themselves by pushing half their bodies into the turf.",
     "Closes like a purse and guards its neighbors. Listen for the muffled clonk of a beetle put back upside down."),
    ("The wisps leave the dry attack for a Sentinel to compare against the next footstep.",
     "Holds a doorway behind stone. Its guard is strongest from the front."),
    ("A low tortoise with one huge upright spool piercing its dome. An undone knot cost it one tool from the funeral row, and it has tightened every strand since.",
     "The taut cord points down the next stripe. Step clear together and let the shell take the strain."),
    ("A standing bell with a single high mallet and a low, empty signing palm. It wound its sentries to keep time after the great chorus fell silent.",
     "Shields itself, sweeps a lane and then tries to answer. Break the Chime Shield on its resonance pad."),
    ("A hound smells the fibres tightening. A Sentinel checks the pull. In rain it presents the dry side of its shield to the nearest hound.",
     "Holds the middle and wards its neighbors. Strike from behind the shield."),
    ("Lurkers scour the silt off the colony's food lanes, hunting the silver worms that bore into a mooring.",
     "Follows the pressure of a moving keel and pulls you under it. Stay off its straight line."),
    ("A Stalker hunts the beetles drawn by fresh sap. A harvester smelling of amber can be mistaken for a walking wound.",
     "Circles to your back before it pounces. Face it, or stand against a wall."),
    ("A Belfry Echo runs the distance to the next post faster than a dog can climb a ladder.",
     "Rings from a vacant post and wears down whoever listens longest. Reach it early."),
];

/// Named champions keep a second shadow (Volume 03).
#[rustfmt::skip]
const CHAMPIONS: [(&str, &str); 5] = [
    ("Its shadow buries breakfast for a litter that has already left.",
     "Leads a Sun-Meadow pack and runs faster than its own shadow. One seedling gets both ears' worth of chaff."),
    ("A congregation of tiny lights bites the shadow of a pruning saw.",
     "Leads a Briar-Thorn pack and closes the lane round one healthy bud."),
    ("It waits for the last walker to go in. The shadow waits for someone to come out.",
     "Leads a pack of Echoes from range. Leave a door ajar behind you."),
    ("It circles six occupied posts and paws the empty seventh hook. The seventh shift was the relief crew.",
     "Leads the hounds on a fixed round. Meet it between two posts."),
    ("It cups both hands over a nesting bird in the rain. The shadow guides a boat under the arch of its arms.",
     "Leads the reef from behind its shells. Close in between its long shots."),
];

pub(super) fn notes(kind: MobKind, champion: u8) -> (&'static str, &'static str) {
    CHAMPIONS
        .get(usize::from(champion).wrapping_sub(1))
        .copied()
        .unwrap_or(SPECIES[kind as usize])
}

pub(super) const fn is_boss(kind: MobKind) -> bool {
    matches!(kind, MobKind::Latchback | MobKind::BellArchon)
}
