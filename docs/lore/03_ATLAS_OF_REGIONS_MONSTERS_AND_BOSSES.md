# Atlas of regions, monsters and bosses

**03 / The boots edition** · [Master index](../design/WORLD_LORE_AND_STORYLINE.md) · [00 World](00_SOLVANE_UNIVERSE_BIBLE.md) · [01 Orders](01_THE_SIX_ORDERS_AND_FOUR_WAYS.md) · [02 Cast](02_FACTIONS_AND_CAST.md) · [04 Chronicle](04_CHRONICLE_OF_THE_SEVEN_TOLLS.md) · [05 Integration](05_LORE_TO_GAME_INTEGRATION_GUIDE.md) · [06 Successes](06_SUCCESSES_PRESTIGE_AND_GAMIFICATION.md)

*On the back of a ticket to Frostspire, in a child's hand*

> If you leave your boots outside the inn to dry, tie them to the inn. We are two streets away now.

[Passage chart](#passage-chart) · [Nine arrivals](#nine-arrivals-in-three-seconds-each) · [The Three Lands](#act-i--the-three-lands-and-the-island-overhead) · [Two expeditions](#act-ii--two-expeditions) · [The long fall](#acts-iii-to-v--the-long-fall) · [Field book](#the-field-book) · [Archmonsters](#archmonsters--read-the-gold) · [Bosses](#eleven-bosses-at-64-px) · [Carved steles](#twelve-carved-dungeon-steles) · [Panoplies](#fifteen-panoplies) · [Heartstones and Heirlooms](#ten-heartstones-and-two-heirlooms) · [Counter and stable](#counter-labels-and-stable-doors)

**For keepers.** Spoilers through First Watch. *Live* means published in this checkout. District extensions, new journeys, art cues, expanded combat and equipment designs are canon for production. Give players only the routes, fights, recipes and rewards the server actually offers. [Volume 05](05_LORE_TO_GAME_INTEGRATION_GUIDE.md) owns that handoff.

## Passage chart

A pilot carries eight charts. Ask how many journeys are worth the fare and she'll give you nine answers. Ask why there are two tickets for the ice and she'll hold the second one over a stove. The lettering comes up in the heat.

### The two-tier Atlas

**Tier 1 · Eight charts.** Keep [the published zone rows](../../crates/server-zone/src/auth_http/discovery.rs) in this order, with their names, ranges, quest text and locks intact. The four frontier charts are both `locked` and `charted_only` today. A level band recommends a visit. Only the right passage grants one.

| Live `zone_id` | Chart · published level range | Existing route | Districts on this chart |
|---|---|---|---|
| `dawnbreak` | Dawnbreak Isle · 1-15 | Starting isle | A to G, live. *Dawnbreak Isle* covers all seven. |
| `valdoria` | Valdoria Mainland · 15-25 | Q0.5 · Dawn-Skiff Certification, Sky-Harbor Pier | `valdoria_mainland` · pier, bridge, Guild Shrine and falls |
| `solmere` | Solmere Marshes · 25-35 | Q1.3 · The Bridge-Keeper's Oath, restore the Mainland Waystone Seal | `solmere_marshes` · tidal causeways and abbey |
| `aethelwood` | Aethelwood Canopy · 35-45 | Q1.3 · The Bridge-Keeper's Oath, restore the Mainland Waystone Seal | `aethelwood_canopy` · Glades and Watchtower |
| `vaelen_koi` | Vaelen-Koi · 30-45 | Bridge of Four Lanterns · speak with the Tide-Cantor | `vaelen_koi_low` · Low Ring 30-45. `four_lantern_high` · High Bend 55-65. |
| `coralis` | Coralis Canopy · 45-65 | Charts of the Singing Reef · craft a Resonance Compass | `coralis_reef` · Glass Alchemist Isle 45-65. `mistveil_atoll` · Drifting School 75-85. |
| `rimehold` | Rimehold · 65-110 | The Brass Icebreaker · forge a Solar-Core Hull Plate | `frostspire_outer` · outer shelf 45-55. `rimehold_inner` · deep fjord 65-110. `cinderreach_kilns` · plateau 65-75. |
| `chorus_rift` | Chorus Rift · 110-200 | Reassembly of the Six Shards | `sunken_foundry` · approach 75-85. `crown_spire` · Crown 85-100. `chorus_rift` · deep expedition 110-200. |

**Tier 2 · Districts.** The guide already gives each row in `districts` an `id`, `zone_id` and `level_range`. Only A to G exist today. A proposed `subarea_id` means the district's own ID on its parent chart. It needs no ninth zone or second list of places. Keep A to G on Dawnbreak. For each landing, add a localized `name`, an `unlock_quest` and its own `locked` flag. Keep raw IDs off tickets, signs and spoken directions.

**One name per landing.** The short forms in [the integration guide](05_LORE_TO_GAME_INTEGRATION_GUIDE.md) refer to the same places. Read `four_lantern` as `four_lantern_high`, `coralis_canopy` as `coralis_reef`, `mistveil` as `mistveil_atoll`, `frostspire` as `frostspire_outer`, `rimehold_fjord` as `rimehold_inner`, `cinderreach` as `cinderreach_kilns` and `chorus_rift_deep` as the `chorus_rift` district. The last shares its spelling with the parent chart. Resolve it as a district. Never create a second row, fare or unlock for an alias.

A monster, source, room or quest belongs at its actual site. Record the outward trip, landing and way back for each new district independently. A visible approach can sit on a sealed chart. The outer shelf opens no route into the fjord. A Crown landing grants no Rift expedition. A skip, a rumor and a Waystone sighting prove nothing about a voyage.

### Nine journeys in road order

| Journey | Main road | What gets you there | What you bring to the next crossing |
|---|---|---|---|
| 1 · [Dawnbreak Isle](#dawnbreak-isle--lv-1-15) | I · Lv 1-15 | Wake on the Dais. | A swinging sliver. Shard I, Dawn-Clapper, stays in the keel. |
| 2 · [Valdoria](#valdoria-mainland--lv-15-25) | I · Lv 15-25 | Take the Dawn-Skiff on Q0.5. | The span impression. Later the voice of I in the Belfry, the First Tuning Fork in Vault I. |
| 3 · [Solmere](#solmere-marshes--lv-25-35) | I · Lv 25-35 | After Q1.3, board at Aethelwood cove for Solmere. | The wave impression, then the Bell-Heart of Vault II and three drafts for II, Tide-Rim. |
| 4 · [Aethelwood](#aethelwood-canopy--lv-35-45) | I · Lv 35-45 | Walk the Living-Root Bridge north. | Root impression, third shoot at III, Root-Crown. Vault III keeps its native Lv 50. |
| 5 · [Frostspire](#frostspire-archipelago--lv-45-55) | II · Lv 45-55 | With the harness, take Orra's shallow boat. | An inside print for Bettar and a hot shoe with no address. |
| 6 · [Four-Lantern Isles](#four-lantern-isles--lv-55-65) | II · Lv 55-65 | Four low rubbings, one kite to the High Bend. | The Great Roll, a corrected chart and the shoe's address. |
| 7 · [Cinderreach](#cinderreach--lv-65-75) | III · Lv 65-75 | Take the plated freight barge after the Roll. | V, Ember-Core, lights the stair under the street. |
| 8 · [Mistveil Atoll](#mistveil-atoll--lv-75-85) | III · Lv 75-85 | Bring the Compass and Siv's chart by way of Coralis. | IV, Gale-Tongue, gives the lull to reach the [Foundry](#the-sunken-foundry--act-iv). |
| 9 · [The Crown Spire](#the-crown-spire--lv-85-100) | IV approach, V · Lv 85-100 | After the Foundry and hearing, take the late airship. | VI, Quiet-Heart, opens the last watch. Only then can all six answer. |

The journal numbers journeys by destination. The [Chronicle](04_CHRONICLE_OF_THE_SEVEN_TOLLS.md) counts crossings separately. The road over the living roots needs neither a title card nor a camera move. The Foundry is a descent on the Crown approach. Test IV before V in the Foundry even though the boat reached V first. The six [Shard seats](00_SOLVANE_UNIVERSE_BIBLE.md#six-tests-one-watch) stay occupied throughout.

## Nine arrivals in three seconds each

One continuous view from the walking camera. One second for the shape, one for the animal, one for the answer. Put the animal on contrasting ground inside the landmark. The shower at the Lanterns can be a single drop from an eave. Never wait for weather, lettering, a voice or control of the camera.

| Region and one landmark, 0 to 1 s | Out of combat, 1 to 2 s | Sound and visible answer, 2 to 3 s |
|---|---|---|
| **Dawnbreak Isle** · The Vista Arch straddles a waterfall with one white braid climbing back up through its middle. A clothesline bows skyward. | A Bell Pup noses up a sleeping Chalk Beetle. Loose seeds spill over the lip. | Harp pluck low, flute high. The rising braid throws the seeds back into the pup's open mouth. |
| **Valdoria** · A bridge wheel taller than the houses winds an empty rescue sling up the face of the falls. | A sleeping Bell-Hound bites down as the line goes taut. One hind leg starts running. | A lute repeats two clipped notes with each tooth. The wheel jerks the empty sling past again. A torn glove hangs on the hook. After Kip, slack rope, open jaws, one long snore. |
| **Solmere** · The Drowned Abbey's green roof breaks the surface like a long dining table. A skiff sails between two chimney pots. | A Tide-Sentinel grazes along a submerged eave. Shells on its breast snap shut from keel to chin as the laden boat passes. | Two celesta drops, then a spoon against glass. The wake opens the shells at a higher seam. The colony has weighed the boat. |
| **Aethelwood** · One spiral Watchtower winds round empty air between a stump and a floating crown. A bedroom hangs from the last turn. | A Briarback smears mud over a strained stair joint. A Thorn-Wisp settles there. | Cello string bends, woodwind slips free. The stair grows sideways around the mud. The bedroom swings clear of a new branch. |
| **Frostspire Archipelago** · An inverted glacier bell fills the harbor beneath transparent ice. Its timber clapper stands on a separate floe. | Sleeping Gearwolves make a spiral over it. One chin presses flat. The pack springs up in a ripple before the clapper moves. | Bowed wire climbs into a brass rattle. A white sheet of sound stands upright in the next street. All the shutters fly open together. |
| **Four-Lantern Isles** · A single bamboo elbow carries a stack of kitchens. Four lamps hang from each sill, one row reflected in black runoff. | A raindrop hits. Three Ink-Spirits fold themselves into a hat over a fourth. Its feet stick out. | Bamboo knock, brush scrape, reed puff, a gap. The fourth lamp shines through the hat. Someone is home under there. |
| **Cinderreach** · An iron shoe carries a whole basalt laundry street past a dark, stationary window. White sheets stream from its heel. | A brood of pale footprint lizards cracks warm eggs in the last tread. At the sweeper's tap they scatter up the cool wall. | One sour shoe nail hits between two steam whistles. A square of firelight passes over the cold house and keeps going. |
| **Mistveil Atoll** · A school hangs upside down under a flying reef ray. A row of desk lamps looks like daylight stars until the desks swing. | A young Singing-Reef Alchimera grazes glass off a kite spar. The spar flexes and the youngster glides on the escaping puff. | Hand drum and long flute drift apart. One chair scrapes. The last desk tips into the wind the others have spent. |
| **The Crown Spire** · A stair hangs one step above its twin in salt glass. A boat wake lifts the lower stair to meet it. | A flock of white salt moths sleeps along the join. One bedside lamp goes out. Only the moths under that window unfurl. | Reed organ cuts off in one room while the next chord holds. A trolley squeaks through the gap. One room can wake alone. |

**At 3840 × 2160 (4K)** the arch, the wheel and the bell cut three holes in the sky. A vertical slit. A toothed circle. A cup below the horizon. Spend the extra detail where things touch. Saliva darkens one side of the rope. A tooth furrow springs back a fibre at a time.

**At 960 × 540 (540p)** the slack loop still cuts a clean U against white water, at least a paw wide. Test all nine in grayscale, muted, then with the camera still and effects off. Keep the bent line, exposed shell band, flattened spiral or single dark window for a late arrival. A viewer must be able to point to who needed the movement. If the tooth costs us the loop, lose the tooth.

**From the fourth second** Trivet may enter, late. Give the first three seconds to the landmark and its animal. The [nine local experts](02_FACTIONS_AND_CAST.md#nine-wrong-experts) can inspect it later.

- On Dawnbreak, wait for the hatch at the forge. By supper Trivet is holding up the inn door. In Valdoria, wait for the dog to let go. Trivet takes the loose end.
- In Solmere it stands inside a drowned chimney pot and supports the abbey. In Aethelwood it braces a floating monolith beside the Briarback's patch of wet mud. It takes the credit for both.
- At Frostspire it bows to the upside-down bell. An icicle bows back. Trivet props it up. At the Lanterns it joins the pile under the paper hat. There is one foot too many.
- At Cinderreach it braces under Old Hob's shoe. Old Hob changes stride. At Mistveil it replaces the missing leg of Siv's stool.

At the Crown it meets its reflection in the salt glass, bracing up at it from below. For the first time, something is holding *it* up.

## Act I | The Three Lands and the island overhead

### Dawnbreak Isle | Lv 1-15

The underside is so wet that anyone standing on the Valdoria bridge can tell when the Elder does his washing. Above, thin limestone walls draw water up their own foundations. Builders leave a gutter between two courses of stone for thirsty swallows. Hearths burn sunwheat chaff. A flute plays the harp's morning tune three notes late.

| District · live band | A reason to stop |
|---|---|
| A · 1-5 · Sun-Bell Citadel & Awakening Dais | Walk through the Vista Arch. Six [schools](01_THE_SIX_ORDERS_AND_FOUR_WAYS.md) have left something that moves. Dust in the two remaining places. Two rings on the floor. A white speck in a drop at nose height. |
| B · 1-5 · Windmill Terraces & Sun-Dew Brook | The Miller braids a vane and the Herbalist roots the bank. Look through the Cascade Plunge Pool for the stripe of the falls climbing the other way. A speck travels against the current. |
| C · 5-9 · Whispering Blossom Grove | A Woodsman cuts a bell in fallen windwood. A real bell hangs low enough for a Briarback to scratch against it. |
| D · 5-9 · Limestone Quarry & Forge Terrace | Pass the tailor's frame on the way to the Initiate Tally Forge. The brass lid is the first good mirror on the road. At the charm's first free swing the speck opens. |
| E · 5-9 · Resonance Amphitheater & Training Yard | The Elder's Ring is inside the rails. The Ring Instructor's moving target patrols outside. The Training Bell-Pup and Dew-Wisp of the teaching story get the best seats at every bout. |
| F · 8-12 · Sunken Cloister & Silent Crypt Courtyard | The Crypt Gate is a side door. The keeper has tied up the bell pull so beginners do not ring it with their packs. |
| G · 12-15 · Sky-Harbor Village, Inn & Dawn-Skiff Docks | Unwrap the bread in Pell's notice about the crab. Press skyfin oil, dry an argument and look for the lantern at the Dawn-Skiff Sky-Pier. The bridge is directly below it. |

**The Menders' Crypt** is the old burial ground for worn tools. A mender can be buried here with the last tool they used. Leave the short end of a **Mender's knot** free and a sneeze will open it.

**The Silent Crypt · Dungeon 14, Lv 8-12.** At the gate the Latchback rehearsal opens after the charm lesson at level 2. The full three rooms open at level 4. Keep both optional, with the charm's knot, first clear and Resonance chests distinct.

1. **Silt Steps.** An Echo Wisp skips between the two bright stripes left by drying racks. The drone once warned workers carrying wet tools. Leave the paired lanes.
2. **Counterweight Hall.** On the Clamp Walk a Cloister Sentinel and Chalk Beetle keep one another upright. Separate the guards around the stone coffins. The small lid has a drawing of a hammer tucked into bed.
3. **Slack Bell.** An undone knot cost Latchback one tool from the funeral row. The tortoise has tightened every strand since. Dodge as a crew and let the shell take the strain. When the rope finally unspools, stay long enough to see the pup discover the hammock.

[Meadow](#sun-meadow-kin) · [Cloister](#hollow-bell-echoes) · [Crypt wagers](#silent-crypt) · [Four island suits](#the-island-drawers)

### Valdoria Mainland | Lv 15-25

**The first and last sight of the bridge.** The way from the skiff to Kip on the west span goes past the wheel. The sling is empty. A torn glove is pinned to its hook. The dog is sound asleep with its teeth locked round the line. Pin the glove high enough to clear a passing party's heads.

> Kip · “Don't call him a good boy. He'll open his mouth to answer, and there goes the rope.”

Keep both props on the walkable pier after a skip. The landing entry reads *Follow the sleeping dog's taut line past the empty sling to Kip at the west rail.* The Plaza Patrol passes the Ancient Oak. The Waterfall Prowler hears a fall with every turn of the bad loop. Slackening the patrol loop leaves the rescue line in the sleeper's teeth.

**The return.** After Q3.1, whichever answer the traveler gave, pass the same post at the same height. His mouth hangs open. The rope lies across his tongue. Nobody speaks. Offer one optional **Good boy.** His tail hits the boards once. He does not wake up.

At the **Sun-Sanctuary of Living Runes**, builders leave a band of uncarved stone at palm height. The people who walk home through spray will finish it. Market awnings button together in Alpine Rain. The air smells of lime dust and pears frying in butter. Listen for a little bronze bell saying *[Careful](00_SOLVANE_UNIVERSE_BIBLE.md#a-practical-test-for-a-haunting)*. Bring the wedge back to the guild.

**Grand Guild Hall.** Two lanterns flank the door at the Guild Shrine. Enter from the south. The hearth, Map Table and twin flights are straight ahead. Go west to the Library, east to the Armory or up to the Guildmaster's Upper Gallery. The [Realm Tally Rope](00_SOLVANE_UNIVERSE_BIBLE.md#the-realm-tally-rope) hangs at the East Gallery pillar. All three tails wear the same sailcloth until you tie a knot of your own.

The map has a short curl under the bridge and a longer stroke behind the waterfall. Follow each in turn. At knee height a second set of directions has been scratched into the wood. *Stairs. Library. Exit.* All three arrows point toward a hole in the skirting board.

**The Sunken Belfry · Belfry of the Bell-Archon, Dungeon 16, Lv 20-25.** Find the hatch at the lower landing of the Valdoria Waystone. Present the span, wave and root impressions together. In the Nave brass and organ come in together. In the Crown pull one voice out of the chord at each phase until a single joint is creaking.

1. **Navigators' Nave, the Dry Wheel.** A Bronze Sentinel protects a Belfry Echo. The sweep of the falling bronze can catch its own guards. One clean strip in the spray shows where the wheel used to run dry.
2. **Pendulum Gallery, the Two Weights.** A Tide Lurker came up the drain and a Thorn Stalker followed working sap down the line. Cross the moving lane. The dry drum can hold a wax cylinder even here.
3. **Spire Crown, the Brake House.** The tender still has one palm open for a signature. Break the shield with the ringing bell or its pad. When the tender sits, peel the flake back. The fracture crosses Merren's cut. Take the mallet away before it copies Kip's question again.

**Knock on the rail** leaves the thumbprint. **Lift the rope** leaves the slack loop. Both relieve Kip. Comfort's fare sleeve turns on the return shaft, recording exactly that answer. Keep it separate from the historical wax in the drum. The route back passes the sleeping dog.

**The Sunken Root-Cellar · Vault I, Lv 20.** Take the other door, behind the waterfall. It smells of old apples. Every family banked a little seed here, including the meadow growers across the water. In a siege winter **Dole, the Last Weigher** let the last sack go for bread. The next spring the people came back with empty hands. A root has grown right through the balance.

Roll a barrel onto the light pan. Split the sack's floor shadow with the hanging screen. Guard the seed that falls through. When its root catches the balance pin, take the **First Tuning Fork**. A miller could tap one grain with it and tell whether a weevil had eaten the middle.

[Wardens](#clockwork-belfry-wardens) · [Belfry wagers](#sunken-belfry) · [Vanguard and Relic](#the-mainland-drawers)

### Solmere Marshes | Lv 25-35

The Stone Causeway runs out of Valdoria into salt marsh. At low water the glazed roofs of the Drowned Abbey shine through reed shadows. At high water the only roofs left belong to the Emerald Terraces, where lavender dries above the old window line. A painted heron points a visitor to the door. Its reflection points a swimmer to the kitchen.

**A Boatful of Stars.** Follow the south-streaming pennant at East Quay. The sign by the sheltered berth reads **Board at Aethelwood cove for Solmere**. Line up the pearls like the handle of a spoon on the Suntide Skiff. A little wire loop shines on the left. Land at Solmere to settle Q2.1. Sailing the other way leaves it open. *A spoon rang under the skiff as we crossed. The Ferrymaster heard it too. Find her at the quay.*

Tide-Cantor Quay smells of hot rope and sharp plum skins. The Solmere Abbey Watch keeps the steps clear. The Solmere Quay Wardens argue with every deep keel. Look for barnacles along the edge of the half-wet step.

**The Drowned Bell-Crypt · Vault II, Lv 35.** Follow the Tidal Causeways to the square of darkness cast by the Sunken Lighthouse. Dive under the bronze lintel. **Prior Ladle** is a colony of shells in a cook's abandoned suit. On the last dry night it closed the shutters on a late supper boat. For three centuries it has tried to seat exactly the people who got in.

Move the jars until the skiff draws safely. Cross the supper benches. Set one more place. The **Bell-Heart of Solmere** beats inside the gate at the actual depth. For the **Tide-Rim**, take an empty boat, a loaded boat and a rescue boat along the moving waterline on the inner abbey wall. An entry in Pell's inventory reads *late service, left hand*. The setting is Merren's.

[Salt-Reef Lurkers](#salt-reef-lurkers) · [The wedding dive](#the-mainland-drawers) · [Low shrines](#four-lantern-isles--lv-55-65)

### Aethelwood Canopy | Lv 35-45

Take the Living-Root Bridge north. Half the pegs on the left have moved since last spring. On the right each loop has a thumb of space for the roots already pushing through. The Canopy Citadels have spiral gutters and detachable bedrooms. When a branch grows toward a neighbor the families pass supper through the windows until one bedroom is unhooked and moved.

In the Amber Glades a cello takes the weight of the moving rock. The high woodwinds come and go on the breaths of the sap-tappers. Aethelwood Glade Spirits keep watch at Hollow Grove. The Aethelwood Monolith Guard traces the shadows under the oldest stones. From the Root-Warden Shrine follow the spring to the spiral Watchtower. An Amber Shard held to the light separates two overlapping silhouettes. One is the Heartroot Sanctum approach. The other is a tower with no ground under it.

**The Hollow Canopy Spire · Vault III, Lv 50.** At the approach, plant unlike grafts on opposite sides of a stone and leave a path between them. The third shoot points to the Root-Crown beneath the highest monolith. In the gap below it a frozen harbor shines from underneath.

**Trestle**, the Orchard Stag, is the oldest Cradle Stag on the nursery road. He has carried a snapped graft between his antlers since the last nursery evacuation. He can set it down only if someone makes a place for a different branch. Guide the charge to the socket, water both banks and shift the peg. He breaks the branch himself. A stone comes down one handspan. The new wood bends. The height holds.

**Three Lines on One Map.** After Q3.1 record the cellar, the Bell-Crypt and the Spire separately on Q3.2, Q3.3 and Q3.4. Finish Trestle's Lv 45-50 capstone before the voyages. Show all three checks on Q3.5. Either Belfry answer leads to *Tomorrow's Waterline* (Q4.1). Those two charts together give Orra a course for Q4.2.

[Briar-Thorn Brood](#briar-thorn-brood) · [The moving orchard](#the-mainland-drawers)

## Act II | Two expeditions

### Frostspire Archipelago | Lv 45-55

When the harbor freezes, the inn quietly becomes the customs house. Vessels are wedged in the street up to the windows of the second floor. A spare door in every gable lets guests walk off the upper deck for supper. Sailors spread pepper paste on white fish, bury the pan in the snow and set someone to guard it from the Gearwolves. The guard gets the skin.

Tall **glacier bells** are carved downward into clear ice. Their clappers hang from timber standing on separate floes. In an **acoustic ice storm** a sound can travel through the harbor floor, break off as a sheet of ice and arrive upright in the next street. Watch the line of flour quivering on the bakery sill. Daub wool on the gable ties. The Watch measures a storm by the number of streets that hear the same cup break.

**An Address in Ice · Q4.2.** At Valdoria fit a practice sled to the harness. Board the *Crooked Penny* with Orra for the outer shelf. Cinderreach's heat keeps the harbor mouth open. In a storm cut the drum completely. Boots on the deck supply its part. The glacier bell owns the skyline, the walking house takes a side street and the door belongs to Nine-Tugs.

**Ice Citadel · Three chambers.** Nine-Tugs used to haul the sled to a rescue house by following the chime sewn into its door. One night the house split away on a floe. She carried a pilot two streets past his family toward a chime still moving out to sea.

1. **The House on Runners.** Doorways slide with the ice. Let a young Gearwolf show the direction of a pull, then cross behind the sled or brace at a porch. Cut a tow line only when its occupied runner is grounded. Find a warm doorknob in a wall of snow.
2. **The Upside-Down Bell.** Each warned lane strikes the floor and returns along the ceiling as a row of falling needles. Place a wool bale under one bell mouth to break the return. The inner surface holds a paw print pressed from below.
3. **Nine-Tugs' Yard.** *Fetch* sends a marked charge toward the old door. *Carry* ties the nearest accessible sled to the pack. Ground the runner and turn its bell into the lee. In *Home* two chimes compete. Move the warm knob to the occupied house and stand out of the tow lane. Nine-Tugs drops the line, scratches at the right door and waits to be let in. On the abandoned route an empty harness still pulls twice.

**Deep fjord.** The harness cannot open *The Brass Icebreaker*. Forge the Solar-Core Hull Plate for Rimehold's Lantern Harbor, Frozen Pine Ridge, geothermal wastes and the inland **Glacier Citadel**. Keep the stamped plate for the kiln freight channel. The freight service can fit its own commissioned plate on the main road. Entering the fjord still needs its own clearance.

**The Stone That Came Down · Q4.3.** A short visit, no second fight. On Orra's return run land beside Bettar's orchard lift. Fit the ice print to the underside of the socket. It fits as a palm fits a tool. Try the First Tuning Fork, the Bell-Heart and the free peg at their three posts. Three keepers call separately. Three replies come home at different times. Their grit draws one coast from three heights. A fourth line in wet ink walks across the page. Stay for Supper II.

This is the end of *The Three Silent Bells*. Harmonic Depth I to X and Echo Attunement belong to those Vaults. The Crypt and Belfry keep their own three Resonance tiers.

[Gearwolves](#frost-bound-gearwolves) · [Ice wagers](#ice-citadel) · [Long Watch](#frostspire-long-watch)

### Four-Lantern Isles | Lv 55-65

Below the mist line, Vaelen-Koi keeps four shrines on the low atoll. Above it, bamboo grows out of the cliff horizontally before remembering which way light comes from. The first bend makes a doorstep. The second supports the next family's roof. Paper workers grow their kitchens in the spaces between. A sauce of smoked plum stones gives a pale broth the color of new ink.

**Low Ring · Lv 30-45.** Solla, the Tide-Cantor, offers *Bridge of Four Lanterns* at Solmere even before Q4.1. Cross the mist bridge on Q4.S1 early or on the way up. A basket comes down with a paper beetle in it. *Lovely boots. We have never met.*

| Lamp and household | Work for the visitor | Rubbing kept for the kite |
|---|---|---|
| Solar · The cook has lit the stove. | Dry the screen above the plum pot. | Stove |
| Gale · A lodger has a bed to spare. | Turn the vane to air the sheets. | Bed |
| Root · A neighbor knows your face. | Brace a spar while she climbs down to sign. | Face |
| Tide · Someone waits by the door. | Float the seal home in its little dish. | Boat |

Take the four households in any order. Scratch-Nib and Breath-Wash haunt the low papers. Light the Low Ring Waystone and collect all four rubbings once. Give each household its due at once. If you did two before taking the ice boat, only two remain.

**The Unwritten Fifth Stroke.** At the bend in *The Windward Margin* (Q4.4), lay the four rubbings on the homecoming chart. The last stroke is the fold in Lio's kite. No one sends you back for dry ink. Lio looks at your feet. “Never met you. Lovely boots.”

**Pagoda Sanctum · Three chambers.** Lio once asked a hungry paper spirit to cover for an absent class. A thousand copies later, **Madam All-Here** still takes attendance at the speed of a frightened clerk.

1. **The Eaves of Four Weathers.** Read the four little stove, bed, face and boat cuts in the lantern rims. Wind moves the paper screens one place each round. Turn one screen to give a smudged spirit a dry patch to stand on. The rim of a fifth light is the wet print of a lamp removed.
2. **The Room Written Sideways.** Strokes drawn on the floor continue up the wall. Their shadows fall back a turn later. Walk through a wet gap or move a blotter into the return line. The sheet under the blotter lists one more seat than the register.
3. **The Great Roll.** *Call* puts a paper copy on the last square each visitor occupied. *Present* lets the copies repeat marked motions. Lead one into a wash tray and watch whose name survives. *Absent* fills every spare sheet. Turn the fourth lantern inward, leaving an unsigned patch for the missing teacher. Madam stops, counts on her own folded fingers and walks out of the book to look for her.

In the light of a window lay the registers over one another. One school has stayed on the books after its pupils left. The other fell off with its pupils aboard. The fruit seller at the gate offers Madam a plum. Give the teacher her page and settle the lantern vote on *The Great Roll* (Q4.5). The corrected chart gives the hot shoe an address.

[Ink-Spirits](#four-lantern-ink-spirits) · [Pagoda wagers](#pagoda-sanctum) · [Margin](#four-lantern-margin)

### A charter off the main course | Coralis Canopy, Lv 45-65

For *Charts of the Singing Reef*, make a Resonance Compass or commission one. Sign the hull if you made it yourself. If you paid the smith, her signature is bigger than the Compass. Sail from Sky-Harbor or Solmere. At the Glass Alchemist Isle the harbor master hands each arrival a glass full of seawater. When the liquid reaches the first etched line by evaporation, the visitor may use the room above the distillery without taking the varnish off the stairs.

Treehouses hang by five roots so one can be cut for repairs. Coral tunes the Alchemist Spire, a rising scrape across glass answered by the hollow clop of a fruit dropping twenty stories. The **Order Respec** rite belongs to this charter alone. Bubble air under a coral plate. One bright star on Siv's chart moves south. You will need the Compass again at Mistveil.

[Alchimeras](#singing-reef-alchimeras) · [Glasswing](#singing-reef-glasswing)

## Acts III to V | The long fall

### Cinderreach | Lv 65-75

**The ash road.** Bring the shoe and corrected chart to Valdoria freight. Take the plated barge. Follow the kick against the cart bed until a lit window passes the boat. Behind it a woman in a nightdress is watering onions.

A street on the ash-glass plateau takes all night to pass a single window. The oldest basalt foundries walk a few handspans after dark on iron shoes. Close to the ground, small pale lizards rush into each footprint for the eggs the heat has just opened. The street sweeper works ahead of the feet, tapping the road to make them scatter.

A chimney belongs to the house below it until sunset. After that it belongs to whoever can walk beside it carrying a wet sheet. Children make pocket money hauling laundry. The first music is a nail out of tune on one shoe, then tuned pipes running on waste steam and women singing the distances between houses. The downbeat arrives with a little puff of white ash.

**The Shoe Yard.** Old Hob carries the Ember-Core. He once stopped to warm a house and picked the street up with his foot. Listen for cobbles inside the iron when he lifts it. A woman has left her apron in the one window that stayed behind.

1. *Heel.* Read the dotted footprint and move a cooling rack out from under it. A side rail lets a lone worker tip two racks in succession.
2. *Sole.* Heat follows the last holder of the tongs. Trade with the next worker or set them in a traveling cradle. Cool the outside of a replacement shoe while its hinge remains hot enough to bend.
3. *Toe.* Let the moving foot make its own last hole in the mould. A perfect shoe locks. A crooked one rolls free and Old Hob puts down the bit of street he has carried for years. His hot crown gives the party a working link to the **Ember-Core**. Beneath the cobbles, a stair made for descending into cloud.

[Strays](#cinderreach-strays) · [Last Kiln](#last-kiln)

### Mistveil Atoll | Lv 75-85

**The two horizons.** With the Resonance Compass and Siv's chart, board the kite barge. Hold the bright point against the edge of the cabin window. The star dives. On the last flying desk a pair of dry socks is pegged to a leg.

The first reef sheds blue light into the sea. The second drifts over your head. A boat moored at low cloud can tie its mast to one and its keel to the other. When the two islands part, let go at the bottom first. This is printed inside every rental boat.

An observatory is anything with a chair and a view of one fixed star. Surveyors sew the day's corrections into kite tails. Visitors eat sour coral pears in hammocks so the seeds land on different islands. Alchimeras shed glass over the nurseries. A little hand drum in the left boat and a long flute in the right drift out of time as the islands separate. When the wind fails, listen for a chair being dragged across a floor.

**The Drifting School.** A hole in a paper sail once let a child fall. The other children hauled her back by the belt. **Vellumwake**, an enormous reef ray, has varnished every sail it can reach ever since. The school is airtight and running out of wind.

1. *Roll call.* Follow the light that passes under the desks before the ray turns. A swept row slides across the gap. A child has marked which desks can take a second rider.
2. *Dead calm.* Peel a strip of varnish from a sail. Each inflated kite takes wind from the next. Use a stool as a temporary tie so the last crew can launch.
3. *Recess.* Vellumwake opens its glass fins to catch the falling desks. Lash the two boats at the mast, let the lower rope go and give the ray a view of the children steering. In the new lee the **Gale-Tongue** shows the duration of a safe descent. The lost wind ration is still going down.

**The second hour.** Rig a relief watch for Orra. Her own name has been entered as the person who will work it. Beside it, the crescent bite of a fare reel. Take the quay yourself or find a rested pilot. Orra spends forty minutes choosing a ribbon. Solla pulls a prize rosette apart for the pin.

That night every island rises the height of a kitchen step. Every cup of water stays exactly where it was.

[Alchimeras](#singing-reef-alchimeras) · [Kite Census](#kite-census)

### The Sunken Foundry | Act IV

**The approach beneath Mistveil · Lv 75-85.** Time the casting basket by Gale-Tongue. Ember-Core lights the underside of Old Hob's stair. Both routes meet below the cloud. The handholds come in two rows, one for a worker going down and one for the same worker coming up too tired to reach.

**The Undershore.** Leave weapons stowed. This stretch has no combat. Slide two hot trays past one another at hip height, move a lantern into the space a door makes and stand aside where the step rises. The shell under your foot tips its lid at [Trivet's angle](00_SOLVANE_UNIVERSE_BIBLE.md#the-white-speck). A mile of lids takes up the movement. Leave the rigging still long enough to see the weight come on.

Dessa can walk the old kitchen without looking. The [hooks on the left](00_SOLVANE_UNIVERSE_BIBLE.md#the-seventh-toll) fit the wire ring on Merren's spoon. A flake the size of your nail opens, closes and disappears into a joint. The white grit in the moulds was shed here.

**The Sunday Hand.** Across the dry threshold the Foundry begins. Pell's crew used an articulated palm to rehearse a change of watch. It held the gate while the cook reached the brake. When the note held, its imitation of a worker stayed on duty. The upstairs gauge has read *relieved* ever since.

1. Fit the worn scale of Haddel Rung's rule to the jig. Get under a raised fingertip. A spoon left in that hollow comes back bent into a ring.
2. Feed the empty place a trial weight. Transfer the gate to physical supports. The fingers peel up one by one.
3. Free the little press. Try the hot meal stamp, then the cold gate lever. The same lamp answers each. Walk the seventeen steps to [Merren's Desk](00_SOLVANE_UNIVERSE_BIBLE.md#seventeen-steps-to-merrens-desk).

**Return basket · Crossing 9.** After Len stops the sixth test, wait for the eggs to pass under Tebb's measuring rod. On the way up, lift the needle from Comfort's wax. Count the lit windows going down past you. [Eleven steps](00_SOLVANE_UNIVERSE_BIBLE.md#eleven-steps-below-the-paint). Kip ties Holl's bootlaces, holds the rope and waits for the two knocks. A traveler returning to the Sky-Pier can lay a hand on the personal eleven-step waterline mark. Nobody else has to move.

[Foundry clothes](#foundry) · [The old watch](#the-night-shift)

### The Crown Spire | Lv 85-100

Take the underside rubbing from the Guild Hall onto the late airship. Let the bow wave raise the reflection a single step. Your image steps off the boat a fraction early. Put your foot down where you please. The reflection draws its foot back.

A sky-citadel hangs a finger's breadth above a salt-glass sea. This was the Archon's retreat. The Still Choir has turned the old audience rooms into wards. A patient can see the sunset through a window in the floor.

All four Ways meet here. Solar heats the salt beds. Root holds their crystalline shapes. Tide brings a skyful of reflected stars up underfoot. Gale makes an inch of air between the true stair and the false one. Tiny white moths live in that inch, mating only when the lamps are put out. The porters sweep the salt away from their wings with brushes made of their own eyelashes.

A reed organ takes its breath from a different room for every chord. A player standing outside one door hears a single quiet flute and someone tuning a child's fiddle for a school concert. In the last room the organ stops on an ordinary breath. A trolley wheel keeps squeaking.

**The Hour Rooms.** Len, the Hour Nurse, has never lost a patient in transfer. Once she renewed a sleeping patient's hour for the convenience of a short-handed ward. The patient missed her daughter's sailing. Her armor is a frame that takes the weight of all the beds on her shoulders. Her frame can protect the whole ward in a single motion. Once it closes nobody inside it can get out.

1. *Rounds.* Each bed shows a separate call sign. Open a path from the marked bed to its own release. Len's rolling partitions close on a printed route. Move through a gap or wedge a partition with the empty trolley.
2. *One hour.* A common lever offers to end the pressure in every lane. One patient is asking to stay. Give each room a working handle before challenging Len's frame. Porters can take the other stations for a lone Bellbearer.
3. *Relief.* Len kneels. There is one last call sign on the inside of her own frame. Put a release in her hand too. Let the patient stay by choice, and let Len put down the ward. The **Quiet-Heart** rests in its housing, accessible to all six crews. Beyond it lies the work of answering the sea.

The lamp in one room stays lit while the tea next door goes cold. Let the traveler walk between the two cups. Keep the third beat, Trivet's third foot and the spoon clear of every award. The [watch](00_SOLVANE_UNIVERSE_BIBLE.md#first-watch) belongs to each traveler. The Mythic route beyond the Crown still waits for *Reassembly of the Six Shards*.

[The Night Shift](#the-night-shift) · [Still Choir clothes](#still-choir)

## The field book

Watch from beyond a leader's notice distance. Follow the animal that takes over when the lookout eats. When both start watching and neither will eat, look for the repeated call.

**Ten families.** Each has five regular species, one family boss and one named Archmonster. Dole weighs the meadow's winter stores across the water. Len's ward frame heads the Night Shift. The Sunday Hand is the eleventh boss, a single Foundry machine. It shares the Shift's repair shops. There is only one of it.

The [live guide](../../crates/server-zone/src/auth_http/discovery.rs) has five populated families, three frontier entries and an `archmonsters` filter. Keep all [17 base records](../../data/content/monsters.toml), the five existing champions, their [resistances](../../crates/sim-core/src/world/combat/species.rs) and [sources](../../data/content/drops.toml). The fifteen existing regular species each have two listed moves. The two bosses have three. Ten of those seventeen records have no direct drop list. The tables below describe the **complete design**, including the extra moves and sources.

**Reading a row.** The number in parentheses is an existing kind. HP is the regular leader's base health. Weak means primary elemental weakness. Neutral contributes no element to a split. The first two spells cover the usual attack and a move, guard or control. The third is a proposed signature with its effect. Each row gives the material left after an ordinary bout. No harvesting a body. For the stationary Ring lesson, issue practice credit once and keep the live lesson untouched. No new fields, enemies or rewards are live by virtue of this book.

Have the server identify bosses with `is_boss`. Before expanding mastery, replace the [fixed species mask](../../crates/server-db/src/achievements.rs) with a record of the five regular species defeated in each family. Preserve old completions. A champion inherits its base kit. A hat, practice dummy or field sighting adds no kill.

**Protect the companions.** The Very Small Auditor and all moss voles stay out of combat. Turncups have no target, loot or hunting entry. Their first identification belongs under the cloud in Act IV. The people of the Still Choir are patients and workers. Only their fittings go on the regular roster. At the Crown challenge Len's frame. Older charts file Cinderreach Strays under *Glacier Kiln-Walkers* and the Night Shift under *Still-Choir Echoes*. Both are index references.

### Sun-Meadow Kin

`sun_meadow` · Dawnbreak · pastures and quarry · **Boss** Dole, the Last Weigher · **Archmonster** Gildwing the First

A chalk shell is a fine place for a seed to spend the night. Beetles cool themselves by pushing half their bodies into the turf. A pup noses them up at dawn, scatters the seeds and licks salt off the hollow. Adults sleep on their backs with a hind foot on a pup so the little ones can't go far in fog.

In Alpine Rain the beetles close like purses. A pack that hears a distress bell under every shell will harry anyone picking one up. Separate the runners from the beetle's guard. Listen for the muffled clonk of a beetle put back upside down.

| Regular species | HP | Weak | Three spells | Material |
|---|---:|---|---|---|
| Bell Pup (7) | 46 | Tide | Brass Snap / Pack Rush / **Seed Toss** scatters bait one square behind the nearest target. | Meadow Down or Bridge Bell |
| Wild Bell-Hound (8) | 84 | Tide | Wild Fang / Hunting Rush / **Fog Count** calls a lone pup back to its flank. | Bridge Bell |
| Chalk Beetle (9) | 88 | Tide | Chalk Crush / Shell Guard / **Burrow-Clamp** anchors the guarded tile until pried loose. | Meadow Down |
| Sock Magpie | 64 | Gale | Heel Peck / Clothesline Dive / **Odd One Out** steals a movement point and hangs it on a reachable peg. | Meadow Down |
| Sunwheat Ram | 92 | Root | Husk Butt / Row Run / **Furrow** pushes a straight row toward a marked bank. | Bridge Bell |

Meadow Down and Bridge Bell go into [Sun-Meadow Kin and Dawnbreak Initiate](#the-island-drawers). On the live practice route the Bell Pup leaves Down at encounter 17 and a Bell at 18.

### Hollow Bell-Echoes

`hollow` · Dawnbreak · Ring and cloister · **Boss** Latchback · **Archmonster** Vesper the Unrung

A cloister wall has listening pockets where an echo can rest between calls. Wisps feed on the wet edge of a sound. They leave the dry attack for a Sentinel to compare against the next footstep. In fog a whole courtyard of them can show a lost walker the way out, one damp footprint at a time.

The Quiet brings the splash before the paw. A hurried traveler looks like two people and an empty cell sounds occupied. Turn a corner. A recovered echo waits there, looking for the person who made the sound.

| Regular species | HP | Weak | Three spells | Material |
|---|---:|---|---|---|
| Hollow Echo (3) | 42 | Neutral | Mute Pulse / Resonant Phase / **Chalk Foot** prints its last pulse behind cover in field bouts only. | Dew Filament |
| Echo Wisp (4) | 54 | Tide | Echo Dart / Fading Note / **Aftertone** returns a shot to the square it just left. | Dew Filament |
| Cloister Sentinel (10) | 105 | Gale | Cloister Toll / Stone Ward / **Shutter** shields a single facing until the hinge turns. | Ley Herb |
| Silt Skater | 62 | Solar | Skim Cut / Glide / **Wet Print** leaves one slow square at the end of its run. | Dew Filament |
| Cord Eel | 70 | Root | Knot Bite / Reel In / **Loose End** binds two neighbors until one crosses the cord. | Ley Herb |

Dew Filament and Latchback's Echo Shell supply [Sun-Dew Artisan and Hollow Echo](#the-island-drawers). The Elder's *Hollow Echo Wisp* is a teaching name for a troubled Dew-Wisp. The Ring's stationary Hollow Echo and the roaming Echo Wisp keep separate portraits.

### Clockwork Belfry Wardens

`clockwork` · Valdoria · west bridge and Belfry · **Boss** Bell-Archon · **Archmonster** Pendulum-Seven

A hound smells the warmth of fibres tightening. A Sentinel checks the pull. A Belfry Echo runs the distance to the next post faster than a dog can climb a ladder. The brass tender records the order of arrivals.

A pulley rubbing an empty loop makes the entire service hear a continual fall. In sunshine a Bell-Hound Alpha and Pup nap with the bell of one resting on the other's ear. In rain a Sentinel presents the dry side of its shield to the nearest hound. A returned glove, turned inside out and full of hot breath, is the best evidence of a finished rescue.

| Regular species | HP | Weak | Three spells | Material |
|---|---:|---|---|---|
| Bell-Hound (0) | 72 | Tide | Bell Bite / Pack Pursuit / **Catch Line** tows a threatened packmate one step clear. | Tally Brass |
| Bronze Sentinel (13) | 72 | Gale | Bronze Toll / Bronze Ward / **Dry-Side Brace** blocks the next shove from the shield side. | Tally Brass |
| Belfry Echo (16) | 48 | Neutral | Overtone / Reverberation / **Relay** sends the next warning from a vacant post. | Amber Shard |
| Spoutfin | 96 | Root | Valve Snap / Scupper Run / **Flush** clears a straight drain and slides everyone in it one tile. | Tally Brass |
| Buckleback | 112 | Solar | Rivet Knock / Clamp Guard / **Glue Time** holds two planks together until a side hit opens the jaw. | Tally Brass |

Tally Brass and Muted Bronze feed [Valdoria Vanguard and Bell-Archon Relic](#the-mainland-drawers). Both hound patrol labels refer to kind 0. A follower has 48 HP. Keep the two visiting species in the Pendulum Gallery.

### Salt-Reef Lurkers

`salt_reef` · Solmere · steps and waterways · **Boss** Prior Ladle · **Archmonster** Skerry the Salt-Crowned

The tallest shell sits behind the visor. Each mouth opens at a different pressure and the whole figure can read the draft of a boat. Lurkers scour the silt off the colony's food lanes, hunting the silver worms that bore into a mooring. At low tide the empty helmets repeat the long vowels of the drowned abbey.

At high water a Sentinel enforcing yesterday's depth tries to drive boats onto the bank. Lurkers follow the pressure of a displaced keel as far as the Pendulum Gallery. Watch for the ranged retreat and the pull. When the mouths open in uneven order, a shallow boat can nose through.

| Regular species | HP | Weak | Three spells | Material |
|---|---:|---|---|---|
| Tide-Sentinel (1) | 82 | Root | Undertow Surge / Receding Tide / **Draft Mark** fires along the old waterline after the target moves. | Reef Thread |
| Tide Lurker (14) | 82 | Root | Riptide / Undertow / **Keel Wake** pulls a wet target one extra square. | Reef Thread |
| Wick Crab | 64 | Solar | Wick Snip / Side Scuttle / **Snuff** extinguishes a lit firing point for one turn. | Reef Thread |
| Window Ray | 76 | Gale | Glass Cut / Eave Glide / **Clean Pane** strips algae cover from a firing lane. | Tide Pearl |
| Ladle Limpet | 110 | Root | Spoon Rap / Cling / **Good Silver** guards one neighbor until the pair separates. | Reef Thread |

Reef Thread makes [Solmere Tide-Caller](#the-mainland-drawers). Gale also finds a way through the first two shells. The Wick Crab clips blackened wicks. Deputy Snip looks the other way. The limpet will never let go of the good spoon.

### Briar-Thorn Brood

`briar_thorn` · Aethelwood · groves, with outlying patrols · **Boss** Trestle · **Archmonster** Bramblemaw the Untamed

A cut starts a courier chain. A sprout lifts a thorn, a wisp carries the sap light, a Briarback brings a bellyful of cool mud to the wound. A Stalker hunts the beetles drawn by fresh sap. After rain the big ones lie down in a row and let smaller animals comb burrs from their flanks.

A scar repeating its first cry keeps the brood on duty for generations. A harvester smelling of amber can be mistaken for a walking wound. On a healed branch the lights scatter to different trunks. A moth lands on the cut.

| Regular species | HP | Weak | Three spells | Material |
|---|---:|---|---|---|
| Thorn Sprout (5) | 62 | Solar | Root Lance / Tangled Roots / **Sap Flag** marks a visible cut for the next courier. | Sap Braid |
| Briarback (6) | 92 | Solar | Briar Bash / Bark Guard / **Cool-Mud Poultice** smothers a burn on a neighboring ally. | Sap Braid |
| Thorn-Wisp (2) | 68 | Solar | Thorn Lash / Briar Snare / **Scar Light** lights the next lane to close. | Sap Braid |
| Thorn Stalker (15) | 68 | Solar | Thorn Pounce / Flanking Hunt / **Amber Scent** turns toward a marked back before pouncing. | Amber Shard |
| Thimble Jay | 56 | Tide | Burr Beak / Branch Hop / **Air Hole** drills a vent through a shield for one attack. | Sap Braid |

Sap Braid makes [Aethelwood Root-Woven](#the-mainland-drawers). Sprout and Briarback have Dawnbreak records, the Stalker a Valdoria record. The Briarback also yields a little to Gale. Trestle is the old Cradle Stag.

### Frost-Bound Gearwolves

`gearwolves` · Frostspire · outer shelf of Rimehold · **Boss** Nine-Tugs · **Archmonster** Ratchet the Twice-Fed

Brass hearts once kept rescue animals warm while they lay over people buried in snow. Over generations the packs learned to fit a discarded heart to a pup themselves. A loose gear in the milk teeth rattles when a pup lies about having eaten.

They hear the strain of ice through their chins. They hunt schools of pale fish from below, drumming until the school rises to a hole. In a storm they sleep in a spiral around one awake heart. The innermost animal hears old distress calls trapped in the layers. A recovered wolf puts its chin down and listens a second time.

| Regular species | HP | Weak | Three spells | Material |
|---|---:|---|---|---|
| Milk-Gear Pup | 78 | Solar | Tin Nip / Scoot / **Second Dinner** doubles back to the last square that held food. | Heart Spring |
| Chin-Listener | 92 | Gale | Jaw Tap / Lie Low / **Sounding** marks the end of the last footfall through ice. | Heart Spring |
| Sled-Hauler | 100 | Gale | Yoke Butt / Harness Up / **Towpath** drags a loaded runner down a marked file. | Heart Spring |
| Vent-Howler | 106 | Tide | Steam Bark / Backdraft / **White Breath** fogs one firing line until it moves. | Heart Spring |
| Boiler-Mastiff | 132 | Tide | Firebox Bite / Plate Brace / **Banked Heat** stores a frontal blow and vents it sideways. | Heart Spring |

Heart Springs go into [Long Watch](#frostspire-long-watch). The overturned bell belongs to the outer Ice Citadel. The echo in its ice can make a rescue line look like somebody pulling a survivor out of a warm den.

### Four-Lantern Ink-Spirits

`ink_spirits` · Vaelen-Koi · Low Ring and High Bend · **Boss** Madam All-Here · **Archmonster** Red-Margin the Unstruck

The first paper spirits lived on discarded exercises. Their voices were the scratch, breath, tap and wash of a brush. They graze on the dry margins of canceled permits, fold themselves into the gutters of books at noon and sleep with one corner sticking out.

A perfect repeated roll feeds them without end. Soon every fresh footprint on an attendance sheet looks like an attempt to erase someone. They will write one traveler into every empty room. A freed spirit leaves enough blank paper to sign for oneself.

| Regular species | HP | Weak | Three spells | Material |
|---|---:|---|---|---|
| Scratch-Nib | 74 | Tide | Quill Prick / Margin Run / **Underline** marks the last written row for a second pass. | Bamboo Sizing |
| Breath-Wash | 86 | Solar | Wet Flick / Curl Up / **Bleed** spreads a wet mark to adjacent paper. | Bamboo Sizing |
| Tap-Seal | 128 | Tide | Seal Blow / Firm Fold / **Witness** pins a copy to the last occupied square. | Bamboo Sizing |
| Fold-Crane | 110 | Solar | Beak Slash / Lift Off / **Paper Roof** covers a neighbor until the crease is turned. | Bamboo Sizing |
| Margin Mimic | 116 | Root | Red Cut / Edge Step / **Ditto** repeats the last visible move along a printed arrow. | Bamboo Sizing |

The first pair lives below the mist, the other three above. Bamboo Sizing from either ring binds [Four-Lantern Margin](#four-lantern-margin).

### Cinderreach Strays

`cinderreach_strays` · Cinderreach · kiln roads on the Rimehold chart · **Boss** Old Hob · **Archmonster** Cold Heel, the Last in Line

The first thing a founder does when a street arrives is count the drains. A loose grate will go twenty miles on its own feet if nobody catches it. The second thing is to put eggs in all the warm places. Something is bound to come out.

The Strays are bits of street that walked off and the little animals that live in their prints. When a house stops getting heat they queue outside the same cold door, carrying soot and hot nails. A laundress lays down a damp shirt. If it dries in patches, the small feet have started moving again.

| Regular species | HP | Weak | Three spells | Material |
|---|---:|---|---|---|
| Footprint Lizard | 94 | Tide | Heel Nip / Cool Wall / **Hatch** breaks an egg crust into slowing grit behind it. | Heat Scale |
| Ash Sifter | 112 | Gale | Soot Spray / Sieve / **Cinder Veil** banks loose ash into low cover. | Heat Scale |
| Hobnail | 154 | Root | Hammerhead / Grip / **Tack Down** fastens a movable rack to the next hole. | Heat Scale |
| Cinder Hen | 120 | Tide | Coal Peck / Brood / **Nest Heat** warms the marked print for one more beat. | Heat Scale |
| Flue Sweep | 126 | Gale | Brush Hook / Flue Climb / **Cross Draught** pushes smoke and loose tongs into the next lane. | Heat Scale |

A walker leaves a Heat Scale in the cobbles. The street crews collect them for [Last Kiln](#last-kiln). The Strays answer the sweeper's tap two houses ahead of the shoe.

### Singing-Reef Alchimeras

`alchimeras` · Coralis · reef and Mistveil updrafts · **Boss** Vellumwake · **Archmonster** Glasschord the Unmuted

At Coralis an alchemist hangs glass cuttings among the roots of a giant banyan. Coral polyps grow around them. A ray grazes the new growth and acquires a shining second skeleton. When it clicks its jaws the skeleton sounds the depth of the reef. A flock asleep under a treehouse sounds like someone setting out very good glasses.

Rain dilutes the top water. The young rise to shed glass and the elders dive to stir up salt. A copied distress chord keeps the elders diving until they drive every boat away from the nursery. Those with air in their plates follow loose branches to Mistveil. When the danger passes they shed one bright scale in the lee of the boat.

| Regular species | HP | Weak | Three spells | Material |
|---|---:|---|---|---|
| Polyp-Rider | 92 | Root | Coral Prick / Hitch / **Live Mooring** grafts one guard plate to a nearby host. | Coralis Filament |
| Caustic Glider | 108 | Gale | Light Fan / Bank / **Focal Line** narrows a broad warning to the brightest row. | Coralis Filament |
| Salt-Stirrer | 130 | Solar | Brine Shot / Deep Dive / **Turn Water** lifts a submerged obstacle into the firing line. | Coralis Filament |
| Banyan Bell-Ray | 158 | Root | Glass Chord / Spread Fin / **Depth Call** marks the next row to rise under a desk. | Kite Cord |
| Varnish-Wing | 142 | Gale | Resin Slash / Seal Edge / **Dead Air** closes the nearest vent until its film is peeled. | Kite Cord |

Gather Coralis Filament for [Glasswing](#singing-reef-glasswing) at the reef, Kite Cord for [Kite Census](#kite-census) from the windward flocks. Vellumwake supplies the Keel Glass for both.

### The Night Shift

`night_shift` · Crown Spire · service corridors and Foundry works · **Boss** Len, the Hour Nurse · **Archmonster** The Uncounted Hour

At midnight a trolley comes round with five clean glasses. Four stay on the tray. The fifth is on a little hook underneath so the person pushing it can have a drink. The hook has worn through twice since there was anybody pushing it.

A call still lit after checkout sends the fittings on another circuit. Partitions draw up for privacy. A second pillow rises where a head used to be. If you can turn the lamp off from inside the room, the trolley stops. The water in the last glass goes quite still.

| Regular species | HP | Weak | Three spells | Material |
|---|---:|---|---|---|
| Night Trolley | 144 | Tide | Wheel Clip / Coast / **Last Glass** slides to shield the last occupied bed. | Ward Brass |
| Polite Partition | 178 | Gale | Panel Sweep / Shut / **Privacy** closes sight along a printed seam. | Ward Brass |
| Call Lamp | 108 | Root | Hot Wick / Swing / **Next Please** redirects the next cart to the lit call. | Ward Brass |
| Second Pillow | 120 | Tide | Feather Burst / Plump / **Take the Weight** catches the first shove into an empty place. | Press Felt |
| Spare Elbow | 160 | Gale | Joint Knock / Brace / **Helping Hand** copies the last lever pull on a marked track. | Press Felt |

A retired fitting yields Ward Brass for [Still Choir](#still-choir) or Press Felt for [Foundry](#foundry). Keep these encounters on the dry service side. The salt moths on the stair are a wild population. A patient can ask a porter to turn the light off and watch them open.

### Archmonsters | Read the gold

A golden aura appears where a pack leader can carry two schedules at once. The second may belong to a vanished pack, an old route or a season that has come early. At a safe distance the shadow gives it away. It feeds or shakes itself dry a little after the body. A bell that insists on one schedule makes the champion defend both.

Only an eligible roaming leader can be replaced. The first five pairings are live. All ten impressions below are proposed cosmetic prints for the field book. During battle the delayed shadow and gold go out. No regular, boss, follower or rare sighting substitutes for a different champion.

| Named Archmonster | Base species | How to tell what it wants | Impression |
|---|---|---|---|
| Gildwing the First | Bell Pup | Its shadow buries breakfast for a litter that has already left. One seedling gets both ears' worth of chaff. | Twin Husks |
| Bramblemaw the Untamed | Thorn-Wisp | A congregation of tiny lights bites the shadow of a pruning saw. Move the saw. The mouth closes round one healthy bud. | Sawtooth Bud |
| Vesper the Unrung | Echo Wisp | It waits for the last walker to go in. The shadow waits for someone to come out. Leave a door ajar. | Strip of Lamplight |
| Pendulum-Seven | Bell-Hound | It circles six occupied posts and paws the empty seventh hook. The seventh shift was the relief crew. | Swinging Collar |
| Skerry the Salt-Crowned | Tide-Sentinel | It cups both hands over a nesting bird in the rain. The shadow guides a boat under the arch of its arms. | Island Visor |
| Ratchet the Twice-Fed | Milk-Gear Pup | The loose gear rattles indignantly throughout the second dinner. Its shadow is already queuing for the first. | Double Ration |
| Red-Margin the Unstruck | Scratch-Nib | The nib crosses out a debt. The shadow crosses out the name. Slip a blotter between them. | Red Hook |
| Cold Heel, the Last in Line | Hobnail | The street leaves. One nail stays warm in a doorstep until a pair of small bare feet has gone indoors. | Square Heel |
| Glasschord the Unmuted | Banyan Bell-Ray | A pilot hears two depths in the same chord. The lower one fits a boat sunk before her grandmother was born. | Second Keel |
| The Uncounted Hour | Night Trolley | Its shadow finishes the round, folds down the little seat and sits there looking out to sea. | Folded Seat |

## Eleven bosses at 64 px

Block in the job in black. Shuffle all eleven portraits at **64 px**. Ask which one guards the seed. Then ask which square to leave. If the player can name the boss but steps into danger, redraw the warning.

Each windup starts one full beat before the consequence. Hold the final pose through resolution. Draw the exact floor footprint with a solid toothed edge for danger, an unbroken bright gap for escape and a differently shaped broken edge for a return. Keep all three legible without color, sound or motion. Retract a canceled warning at once. Snap to the confirmed pose if a phase is skipped. Suppress prestige effects, camera motion and Trivet's floor model before losing a single tile edge.

### Four spells per boss

Use **3.05x HP** as the design target against the median of the five regular leaders in the family. Round to the nearest whole point, halves up. The Hand uses the Night Shift median for comparison only. Time the actual puzzle separately. These are encounter design values for the expanded roster. They do not rebalance the live dungeons.

| Boss | Family median | Target HP | Four spells | Boss material |
|---|---:|---:|---|---|
| Dole, the Last Weigher | 84 | 256 | Short Measure / Hunger / Seed / Planting | Measure Weight |
| Latchback | 62 | 189 | Vault Slam / Crypt Lock / Slack Bell / Short End | Echo Shell |
| Bell-Archon | 72 | 220 | Chime Cleave / Belfry Sweep / Chime Shield / Signing Palm | Muted Bronze |
| Prior Ladle | 82 | 250 | Salt Line / Deep Channel / Closing Gate / Late Sitting | Rim Shell |
| Trestle | 68 | 207 | Rack / Socket Charge / Graft / Lowering | Shed Tine |
| Nine-Tugs | 100 | 305 | Fetch / Carry / False Chime / Home | Brass Milk-Tooth |
| Madam All-Here | 110 | 336 | Call / Present / Ditto Step / Absent | Fourth Seal |
| Old Hob | 120 | 366 | Heel / Sole / Hot Tongs / Toe | Crooked Rivet |
| Vellumwake | 130 | 397 | Roll Call / Dead Calm / Borrowed Wind / Recess | Keel Glass |
| The Sunday Hand | 144 | 439 | Setting / Service / Trial Grip / Washing Up | Blank Press Tin |
| Len, the Hour Nurse | 144 | 439 | Rounds / Draw Curtain / One Hour / Relief | Released Call Tab |

**Live exceptions.** [Latchback](../../crates/sim-core/src/world/combat/sanctuary.rs) has 190 HP, three listed spells, a repeating stripe and a finish. No invented health gates. [Bell-Archon](../../crates/sim-core/src/world/combat/belfry.rs) has 360 HP, three listed spells and thresholds strictly below 65% and 30%. Two large new Wardens leave the median at 72. The live tender is still 5x that figure. In the proposed four-spell versions **Short End** turns the next cord a quarter turn and **Signing Palm** raises a guard on the empty hand. Neither requires a stele.

### Silhouettes and phase tells

| Boss and black outline | First warning | Change of shape and counterplay | Last change and release |
|---|---|---|---|
| **Latchback** · Low tortoise, one huge upright spool piercing its dome | Vault Slam tucks all four feet. Crypt Lock cinches the belt. The taut cord points down the active stripe. | The spool flips a quarter turn as the stripe changes axis. Step off together. The whole shell buckles inward on a clean dodge. | On victory the spool falls sideways. Its bindings open into a hammock and the pup rolls straight over the far edge. Leave it asleep on the second try. |
| **Bell-Archon** · Standing bell with a single high mallet and a low, empty signing palm | First Toll tips the mallet edge-on above one lane. | Counterpoint opens the bell into two jaws. A brass rib points to the ringing bell. Strike it or step on its pad. Spread the mallet head only for an actual parallel sweep. | Final Peal crosses handle and head over one central rivet. The intersection hits once. Displace the tender to cancel the warning. Seated, it still tries to answer Kip. Take the mallet. |
| **Dole, the Last Weigher** · Walking balance on one root leg, two sagging pans | Hunger tips the short measure. A bright grain stream spills from the low pan lip onto the exact floor squares that will slide. Brace at the rim or roll a barrel onto the light pan. | Seed stamps a dark-edged sack shadow on the floor. Turn the screen to bisect it. Stand in the lit safe wedge as both pans sink. | Planting turns one pan inside out into a scoop. Guard the sprout beneath it. The root snags the pin and the fork slips free. |
| **Prior Ladle** · A diving suit crowned by three nested spoon bowls, no visible head | First sitting bares the chest's salt stripe. Shift jars out of the deep channel. On inspection one tiny chest shell wears a wedding ring. | Second sitting opens the suit into a table of shells. Beat the closing gate across the benches. Float a bowl to set the new depth. | Late kitchen opens every shell except the one at the end. Set one more place. The colony parts wide enough for a boat. |
| **Trestle** · A stag carrying a straight dead lintel between wildly unequal antlers | Rack drops one tine toward the charge. Clear the landing or line up the stone socket. | Graft spans the gap with a second moving stone. Water both sides and leave a wild lane. The stag hangs briefly by the branch. | The lowering tips the whole orchard. Brace one tine, lower the other with the peg. Trestle snaps the branch himself. |
| **Nine-Tugs** · Low racing wolf inside a steep triangular tow yoke, harness trailing like a second tail | Fetch flares the cheek plates toward the old door. Clear the tow lane. | Carry fans the harness over the nearest reachable sled. Ground its runner, turn its bell into the lee. | Home splits the ice into two door reflections. Set the warm knob at the occupied house. She slips the triangle and scratches there. The empty harness keeps pulling. |
| **Madam All-Here** · A pleated fan skirt with a narrow brush spine and four square cuffs | Call stamps a paper heel on each last occupied square. | Present unfolds the skirt into marching copies. Each repeats the marked step. Lead one into the wash tray. | Absent wraps the room in one continuous sheet. Turn the fourth lantern inward. A door tears open in the blank. She steps through, small enough to accept a plum. |
| **Old Hob** · A block of chimneys balanced on one immense rocker shoe | Heel lifts a fringe of cobbles. Move the cooling racks clear of the dotted print. | Sole opens a furnace door underfoot. Heat follows the tongs. Trade hands or use the traveling cradle. Cool the rim, keep the hinge supple. | Toe curls the entire street upward. Let the moving foot punch the last hole off center. The street peels free with laundry still pegged out. |
| **Vellumwake** · A glass delta with a comb of hanging desks and a trailing kite spine | Roll call sweeps a bright fan under the next row. Board a braced desk. | Dead calm clamps both wings into a sealed envelope. Peel the varnish and tie off at the stool to share the last puff. | Recess flings the fins open beneath falling desks. Lash the masts, cut the lower tie and let the children steer where the ray can see them. |
| **The Sunday Hand** · Five fingers descending from an overhead wrist, one missing knuckle bridged by a spoon ring | Setting presses a giant handprint into white grit. Get under a raised fingertip. | Service splits the fingers into parallel braces. Give the trial grip a weight in the empty place. The fingers peel up one by one. | Washing up turns the palm to the ceiling. Support the gate, unhook the press. Two handles glisten in one grease print. Try them separately. |
| **Len, the Hour Nurse** · A small upright figure carrying a ward of iron bedsteads like a pair of tall combs | Rounds tips the active comb forward 15 degrees. A bright brass wheel spark runs the exact threatened floor track one full beat before the partition slides. Roll the trolley into the bright brass wedge to hold the safe gap. | One hour folds the combs into one crushing lever. Fit a separate release at every bed. Porters cover the other stations solo. | Relief brings the whole ward to its knees. One call tab swings inside her frame. Put the last handle into Len's own hand. |

A small clue comes second. Zoom in on the ring after seeing the whole diving suit open. The tiny owner of the [Foam Seal](#the-mainland-drawers) has finally got it out of its mouth.

**Every keeper stays freed.** After a first rescue, a repeat is a practice run agreed with the keeper. The gift is left out for the crew. Nine-Tugs has offered to do it again. She thinks it's a game. She is right. Len holds your coat and comments while the frame runs by itself. Keep [the signs of recovery](02_FACTIONS_AND_CAST.md#the-people-on-the-other-side-of-a-boss-bar) on the road between attempts.

## Twelve carved dungeon steles

A stone stands inside the door before initiative. The mason had room for sixteen words. Cut only the italic line into its face. Keep the longer readings in the wardrobe book on the facing page. The rule, the exit and the reward are always in plain sight.

1. **Read** lifts a free rubbing for the Lore Grimoire. Take it back to the Library or leave immediately. Reading never arms the room.
2. **Try the carving** moves a real part of the stone. A palm-sized model shows the harmless floor pattern, the safe route and the return. Offer the same preview in text.
3. **Accept for this room** needs every active fighter's consent. A solo traveler can work every prop. Walking past, canceling or declining leaves the ordinary room open. The Crypt rehearsal has no wager.
4. Use one modifier in one room. It clears on exit or wipe. A retry begins unarmed. Check the combined marks for a legal way out in initiative order, including occupied tiles and movement left. Fold the miniature shut and say why if the added hazard is impossible. Never apply an invisible hit.
5. The first modified clear guarantees each participant the named cosmetic, once even across reconnects. Wear it at rest, with no stats. Ordinary clears still pay their materials. No story, set piece, recipe or boss gift depends on a wager. [Volume 06](06_SUCCESSES_PRESTIGE_AND_GAMIFICATION.md#7-twelve-stele-cosmetics-and-six-wardrobe-sets) owns Successes and the collections of three.

### Silent Crypt

A real cord runs through the limestone.

| Room and gesture | Carving · 16 words | Wager and way through | First clear |
|---|---|---|---|
| Silent Crypt 1 · Silt Steps · pull both cords | *Wipe your feet. The dead all did. You can still see which of them meant it.* | Each drying stripe leaves a slow tile at its marked end for one round. Cross through the middle. | Silt Hem, cape border |
| Crypt 2 · Counterweight Hall · lift the hammer knot | *When the hammer goes to sleep, who will hold the mountain off its little wooden head?* | Adjacent guards share a shield. Draw the Beetle round a coffin to split them. | Hammer's Nightcap, hat in hero and Trivet sizes |
| Crypt 3 · Slack Bell · tuck the short end | *One more turn for safety. One more turn for safety. One more. He hasn't slept since.* | Latchback gains guard whenever a stripe catches a hero. Clear the stripe together to strip that guard. | Bedtime Loop, hammock brooch |

### Sunken Belfry

A brass axle turns in basalt.

| Room and gesture | Carving · 16 words | Wager and way through | First clear |
|---|---|---|---|
| Sunken Belfry 1 · Navigators' Nave · wind the dry spoke | *The wheel has learned the weight of drowning. Can it tell a sailor from a stone?* | The Sentinel gains guard on dry ground. Lure it into the warned sweep to wash the guard off. | Dry Spoke, shield boss |
| Belfry 2 · Pendulum Gallery · turn the axle back | *Everything that swings away is on its way back. Ask anyone who has slammed a door.* | Each new sweep repeats once next round before the pattern advances. Leave the marked lane clear twice. | Return Weight, belt pendant |
| Belfry 3 · Spire Crown · split the brass pin | *Two hands came down in bronze. Where is the hand that lets the living climb again?* | Keep both exposed rounds. The pad and four orthogonal neighbors erupt next turn. The next sweep widens by one lane. Follow the marked exit toward the tender. | Open Palm, glove stamp |

### Ice Citadel

Pull a wool plug from the clear ice.

| Room and gesture | Carving · 16 words | Wager and way through | First clear |
|---|---|---|---|
| Frostspire Ice Citadel 1 · House on Runners · slide the wool stop | *The north wind stole our house at supper. We finished the soup. Seemed rude not to.* | An ungrounded runner slides one extra marked square. Brace at the nearer porch before cutting a line. | Porch Snow, boot trim |
| Ice Citadel 2 · Upside-Down Bell · draw out the plug | *No singing in the street. Last winter somebody's chorus came back and took the bakery sign.* | A wool bale muffles one return, then freezes. Move the spare beneath the next mouth. | Mute Fleece, ear covers |
| Ice Citadel 3 · Nine-Tugs' Yard · press a paw into wool | *If the sea rings every doorbell, will the faithful bring the drowned to every door tonight?* | Each false chime pulls the sled one marked square seaward. Ground it before moving the knob. | Ninth Print, sled pennant |

### Pagoda Sanctum

The paper hinge has survived four roofs.

| Room and gesture | Carving · 16 words | Wager and way through | First clear |
|---|---|---|---|
| Four-Lantern Pagoda Sanctum 1 · Eaves of Four Weathers · pleat the corner | *Room under here for one more. We've said that four times and been right every time.* | Screens travel two places each round. Turn the screen two places upstream to shelter the spirit. | Rain Beetle, folded hat pin |
| Pagoda 2 · Room Written Sideways · unfold the margin | *Kindly finish your sentences. The wall has started doing it for us. Its spelling is frightening.* | Each stroke casts a second shadow one round after the first. Keep the blotter in place through both. | Walking Stroke, sleeve piping |
| Pagoda 3 · Great Roll · fold the face inward | *Every child is present. Every child is always present. Some have children of their own now.* | A copy washed away leaves a blot for one round. Wash away from the unsigned patch, then turn the lamp. | Fourth Shade, lantern skin |

### Spire Crown timing

**Break the Chime Shield.** Strike the ringing bell or step onto its [resonance pad](../../crates/kernel/src/dungeon.rs). The incoming pulse clears as usual. Preserve **both exposed rounds**. Mark the pad and the four cells touching its sides in brass. Show the next sweep's extra lane separately. Nothing erupts on the breaking step.

**Next turn.** Let the fighter move and attack before the delayed brass counter-ring erupts. Widen only the next sweep by **one lane**. If the two warnings coincide, show their combined footprint before movement. Check the actual route for every fighter in turn. A solo blade needs a safe path to an adjacent strike during exposure, with attack points left to make it. Try the other side if the added lane cuts off that path. Suppress the extra hazard if neither side works. Never take a round of exposure as payment.

**Solo check.** On the [room 3 floor](../../crates/sim-core/src/world/combat/templates.rs), put the tender at (9, 6) and the fighter on the east pad at (9, 7). The vertical pair runs through columns 9 and 7. Add column 8. Step through (10, 7) to (10, 6). Two of three movement points put the fighter beside the tender, outside the cross and all three lanes. An added column 10 would close that approach. For a horizontal pair on rows 7 and 5, widen to row 8 and use the same path.

A different pad can put the tender more than two full walks away. Preview the actual break, including a bell struck from a distance. If the ordinary board already puts every adjacent strike out of reach, leave that break uncharged. Recheck after displacement. Getting off the mark and getting a hit are two different tests.

**One trip through the book.** Open Bedtime Loop in Items. Follow Slack Bell to Latchback, then Echo Shell, the recipe at stand 3 or 7, Crypt Belt, Hollow Echo and the fitting mirror. The sleeping pup leads to L01 if found, otherwise to the Ring rail. Pin its wager in Successes. Back returns to the same stone with its switch off. A carbon copy can replace a missed reading. Neither a second clear nor a party waiting at the shelf is required.

## Fifteen panoplies

At the fitting mirror, turn the coat inside out. Let the player see the flour, the pocket drawing and the second ticket. Keep the numbers and the actual source above the story. A wedding ring in a portrait never substitutes for the recipe that makes it.

**Eight registered suits, 36 pieces.** The [registry](../../crates/server-db/src/registry.rs) owns membership and cumulative bonuses. Stand numbers below follow the [family recipes](../../crates/server-db/src/family.rs) and their [mainland equivalents](../../crates/server-db/src/workshop.rs). Preserve all existing recipes, first clears and other sources. The following lines supply the small print.

**Boss gifts.** In the expanded design, an ordinary full clear guarantees the boss material in the [four-spell table](#four-spells-per-boss). Add one on first clear and two for a separate tactical challenge, each bonus once per hero. A practice lesson is distinct from a full repeat. A wager pays its own cosmetic. Use the [Success ledger](06_SUCCESSES_PRESTIGE_AND_GAMIFICATION.md#1-the-90-success-ledger) for claims. A reader can dress from ordinary clears without a rare spawn, a stele or a particular answer.

For the three Vault keepers, add a second recipe at the same family stand. The keeper's gift takes the first ingredient slot. Keep the ordinary recipes available. Latchback and the tender already supply Echo Shell and Muted Bronze on paid replays.

| Vault keeper | Alternative finish | Same piece |
|---|---|---|
| I · Dole | 1 Measure Weight and 2 Amber Shards | Vanguard Belt |
| II · Prior Ladle | 1 Rim Shell and 3 Tide Pearls | Foam Seal |
| III · Trestle | 1 Shed Tine and 4 Amber Shards | Amber Bough |

### The island drawers

#### Sun-Meadow Kin | The fifth chick

Stand 1 or 7 · Meadow Down and Ley Herb.

- **Thistledown Cap** · *The nest came down with the cap. Its owner followed, scolding, all the way to breakfast.*
- **Hopstep Boots** · *One sole wore smooth climbing the same tree. The mother kept throwing the cap back down.*
- **Pollen Sash** · *Four hungry beaks appeared in the lining just as the judge called for a quiet room.*
- **First Chime** · *We fitted four little leg bands. The pebble in the nest has started asking for one.*

#### Dawnbreak Initiate | A dog's directions

Stand 4 or 7 · Bridge Bell and Amber Shard.

- **Helm Sun Crest** · *The guard bent the crest to point at the inn. It works until he turns round.*
- **Crescent Blades** · *In fog the left blade whistles. The pup at the inn joins in, with no technique.*
- **Warden Cape** · *A dog drew this map in mud. Every street in the village goes under a table.*
- **Dawnbreak Boots** · *Four paw prints end beside the little bed. The boots stayed on guard until morning.*

#### Sun-Dew Artisan | Soundings after bedtime

Stand 6 or 8 · Dew Filament and Tide Pearl.

- **Astral Crown** · *A pearl slipped below the other stars. The apprentice asked the jeweler to leave it there.*
- **Spirit Orb** · *Breathe on it and it warms. The nursery has drawn a face in it every morning.*
- **Guild Mantle** · *A child chalked a sum across the hem. Six sailors kept it dry in a gale.*
- **Sun-Dew Amulet** · *The divers paid their youngest surveyor in cake. She missed the abbey floor by one spoon.*

#### Hollow Echo | Last descent

Stand 3 or 7 · Echo Shell and Ley Herb.

- **Crypt Belt** · *Twenty notches, one for every rung, and a daughter counting aloud until he answered.*
- **Echo Ring** · *The old mender tapped every rung twice. One tap came back from inside his own pocket.*
- **Mender Boots** · *For thirty years the toes faced the shaft. Tonight he pointed them at the kitchen.*
- **Resonance Breastplate** · *When he hung it up for good, somebody downstairs unlaced a very heavy pair of boots.*

### The mainland drawers

#### Valdoria Vanguard | The miller's daughter

Stand 4 or 7 · Tally Brass and Amber Shard. The two-handed Bell Hammer and Sun Buckler are alternatives. Six clues, five wearable at once.

- **Ranger Hood** · *Six months of flour dust hid the forest. A shower brought back every path but one.*
- **Vanguard Belt** · *The smallest buckle in the Watch came off the flour sack she carried to her interview.*
- **Vanguard Greaves** · *She polished one knee crawling under the span. The other still bears the mill cat's scratches.*
- **Watch Knot** · *Her fingers stopped halfway down the gloves. She tied the empty ends together around the line.*
- **Bell Hammer** · *She rang until both palms bled. At the mill they danced to the change of shift.*
- **Sun Buckler** · *She flashed sunlight into the bakery. Nine streets came running with buckets and found the rope.*

#### Bell-Archon Relic | The upward arrow

Stand 4 or 7 · Muted Bronze and Amber Shard. The word *Relic* on the sign costs no Heartstone slot.

- **Astral Staff** · *They sawed a tide reader's staff short to fit the wheel. The offcut came up waving.*
- **Aegis Tower** · *Nine names chalked on the back. She held the door until she had rubbed out nine.*
- **Rune Pack** · *The pack came up light. Inside, a child's drawing showed exactly where the last man lay.*
- **Carillon Breastplate** · *Some careful hand scratched an upward arrow beside his name. He wore it against his skin.*

#### Solmere Tide-Caller | The wedding dive

Stand 6 or 8 · Reef Thread and Tide Pearl. Foam Seal and Ebb Loop take separate ring slots.

- **Eddy Crook** · *She hooked the roof beam to steady herself. The whole abbey leaned in for the question.*
- **Salt-Skip Boots** · *The groom planted both feet on the ceiling to keep the bouquet inside the last bubble.*
- **Foam Seal** · *One wedding ring arrived in a cup of air. The smallest guest swallowed it by mistake.*
- **Ebb Loop** · *Three divers offered the crab a better ring. It held out for a piece of cake.*
- **Wake Silk** · *Two names run the length of the train. Twenty-seven fish signed as witnesses in tiny bites.*

#### Aethelwood Root-Woven | Moving day

Stand 5 or 9 · Sap Braid and Amber Shard. The Canopy Maul takes both hands. The little doorstone is a charm.

- **Amber Bough** · *We left the postman an arrow cut into a branch. By spring it pointed straight up.*
- **Heartwood Cuirass** · *They took the lintel when they moved. The children can still stand against their father's chest.*
- **Sun-Graft Belt** · *Once this strap went round the kitchen. Then the kitchen put out a breakfast room.*
- **Canopy Maul** · *Half the village hung from the handle. The last peg came loose when somebody sneezed.*
- **Resonance Shard** · *Set the little doorstone down anywhere. By supper the ants will have found the new pantry.*

### Seven frontier suits

**32 proposed pieces.** Each new recipe pairs the named boss gift with the local stock. The fourth piece shows what the keeper chose to leave behind. Add each bonus once at two, three and four pieces. A five-piece suit adds one more at five. Show only reachable thresholds. The sockets below follow the pieces in order. All main hands here are one-handed. No set borrows the Companion slot or counts a Heartstone or Heirloom.

#### Frostspire Long Watch

**The missing station · 5 pieces.** Nine-Tugs leaves **Brass Milk-Tooth**. Pair it with Heart Spring. Head, offhand, boots, amulet, cloak.

- **Chin Plate** · *She slept with her cheek against the harbor. At dawn her teeth knew where to dig.*
- **Tow Mitts** · *The wolf warmed his frozen thumb in her mouth, then led his hand to the buckle.*
- **Doorstep Greaves** · *Here the pilot stepped off the sled. His front door went on another two miles.*
- **Milk-Tooth Toggle** · *She left it in my boot. I wear odd boots now, in case she wants it.*
- **Lee Cloak** · *Hold the hem to the wind and all the sewn-in whistles call different dogs home.*

#### Four-Lantern Margin

**A private address · 5 pieces.** Madam All-Here leaves **Fourth Seal**. Pair it with Bamboo Sizing. Cloak, boots, main hand, ring, head.

- **Sleeve of Corrections** · *A clerk washed out the birth date. Every year a plum stain returns on the day.*
- **Gutter Shoes** · *A child walked the length of the register barefoot. The shoes carried her surname out separately.*
- **Roof-Paper Fan** · *She wrote the new address on the rainy side. Her sister knew to bring a basin.*
- **Thumbed Seal** · *She stamped me present. I was halfway out of the window at the time, holding biscuits.*
- **Blotter Cap** · *Turn it inside out to read the names of everyone excused for having measles twice.*

#### Singing-Reef Glasswing

**The fifth root · 4 pieces.** Vellumwake leaves **Keel Glass**. Pair it with Coralis Filament. Main hand, ring, cloak, belt.

- **Banyan Hook** · *Four roots held the school steady. The fifth was busy lowering a classroom into a boat.*
- **Singing Cuff** · *Each hand on the rescue rope left a note. The teacher could pick out the twins.*
- **Glasswing Shawl** · *The last child landed laughing. All those little glass voices together sounded exactly like rain.*
- **Varnish Buckle** · *Nobody leaves until it's dry, said the teacher. That was spring. We have a choir now.*

#### Last Kiln

**A traveling street · 5 pieces.** Old Hob leaves **Crooked Rivet**. Pair it with Heat Scale. Head, boots, main hand, belt, ring.

- **Sweep's Hood** · *I ran ahead to scare the lizards off. Six rode the whole route in my hood.*
- **Shoe Nails** · *My father recognized our missing street by the crooked nail he could never hammer flat.*
- **Laundry Tongs** · *Three winters after the furnace took our house, I got my shirt back. Perfectly dry.*
- **Door-Key Belt** · *He carried our street for years before anyone thought to tell him which house was ours.*
- **Ninth Window Ring** · *Turn it towards the fire. There. That's our street, just coming round the bend.*

#### Kite Census

**School fare · 4 pieces.** Vellumwake leaves **Keel Glass**. Pair it with Kite Cord. Breastplate, ring, boots, offhand.

- **Tacking Coat** · *Someone sewed a seat into the back. A small passenger has been letting out the seams.*
- **Wind Share** · *Counted as a passenger for eleven years. Always had the window. Never paid.*
- **Starboard Slipper** · *Found tied to a flying desk. Its owner wants the multiplication table under the sole returned.*
- **Spare Mitten** · *One mitten on a forty-foot string. Some parent, somewhere, is still holding the other end.*

#### Foundry

**The other hand · 5 pieces.** The Sunday Hand leaves **Blank Press Tin**. Pair it with Press Felt. Offhand, cloak, breastplate, belt, ring.

- **Moulder's Mitt** · *Five fingers burned through. A bright circle of clean wool where Merren's spoon ring had rested.*
- **Bowl Sling** · *Pell stitched it to hang on Merren's left. The brake left no room on her right.*
- **White Grit Apron** · *She washed it until her knuckles split. The knees were still wet on the inside.*
- **Late-Shift Belt** · *Two holes are worn. His, and one much tighter, from the night she took his shift.*
- **Sunday Ring** · *Fifty-two tiny nicks inside the band. On the outside, one Sunday marked for the two of them.*

#### Still Choir

**The concert · 4 pieces.** Len leaves **Released Call Tab**. Pair it with Ward Brass. Head, boots, breastplate, ring.

- **Porter's Lashes** · *She brushed a moth from my cuff. It settled on the only child playing in time.*
- **Concert Slippers** · *The porter took the longest route around the ward so I could hear the last verse.*
- **The Quiet Apron** · *Two tickets in her pocket, both torn. She had a child on that stage too.*
- **Call-Bell Cuff** · *Ring once for water, twice for company. The second ring has worn the brass quite thin.*

## Ten Heartstones and two Heirlooms

A **Heartstone** is a Relic that remembers the first time someone took a burden quite out of another's hands. An **Heirloom** is an Epic passed down with the job unfinished. Wear at most one of each if the sockets fit. Neither counts toward a set.

### Ten burdens lifted

- **Heart of the Unrung Bell** · *In the dark he reached for the mallet and shook hands. Somebody had got there first.*
- **Tideglass Prism** · *The diver gave her last breath away. The glass opened a second chamber just for her.*
- **The Finishing Knot** · *Latchback took the rope between his teeth so the old woman could sneeze with both hands.*
- **The Orchard's Address** · *The postman fell asleep against the trunk. By dawn the tree had delivered every letter.*
- **The Ninth Tug** · *Eight teeth lost the icy rope. A pup's single brass tooth brought the pilot ashore.*
- **A Light Left In** · *She had held the paper roof up all night. At dawn her shadow took over.*
- **Heat for Number Nine** · *Eight cold houses passed the stone along. In the ninth, the sweeper finally thawed her fingers.*
- **A Chair for One** · *Siv stood to give the last egg room. A hundred tiny feet lifted her gently aboard.*
- **Supper Held** · *He slid the hot tray out of her hands. The soup kept the shape of her thumbs.*
- **One Hour of Terrible Fiddle** · *My relief came early. I heard my daughter miss the first note as well as the last.*

### Two unfinished jobs

- **Clapper-Ring of Stillness** · *He caught the hammer on his wedding ring. One more blow should make it round again.*
- **Bark Sun** · *Two grips inside the shield. The lower one is sticky with jam and growing higher every year.*

### From the cabinet to the Grimoire

Follow each card to its keeper, material source, recipe, [reading](04_CHRONICLE_OF_THE_SEVEN_TOLLS.md) and [related Success](06_SUCCESSES_PRESTIGE_AND_GAMIFICATION.md#1-the-90-success-ledger). The last two columns are pointers. A leaf, a Success claim or a story association never acts as a recipe ingredient. Show only a safe landmark for an unread page. Reading order can differ from shelf order.

**Live.** The [bound token](../../crates/server-db/src/dungeon/chest.rs) comes from an admitted Resonance replay of Crypt 14 or Belfry 16, one per completed run at any of the three tiers. Use the [actual chase recipes](../../crates/server-db/src/family.rs) and [ownership checks](../../crates/server-db/src/workshop.rs). The two Belfry crafts also require a paid Belfry clear. Only the Heart of the Unrung Bell has the separate [Tier 3 unowned drop](../../data/content/drops.toml), 2% at the Belfry.

**Design.** The other eight Heartstones use the same Boss Relic Tokens plus one local gift, at the relevant keeper's bench. The gift is available on an ordinary full clear. Ten tokens is the proposed cost for each. Leave all eight out of the live inventory until their routes exist.

| Piece · status | Keeper and place | Token route | Grimoire | Related Success |
|---|---|---|---|---|
| Heart of the Unrung Bell · live Relic | Bell-Archon · Belfry | 10 · Lv 25 · stands 4 or 7 · `chase/amulet_unrung_heart` | A · L03 | `belfry` |
| Tideglass Prism · live Relic | Prior Ladle · Vault II story. Tide-Sentinel supplies the thread. | 10 and 5 Reef Thread · Lv 35 · stands 6 or 8 · `chase/charm_tideglass` | B · L05 | `salt_reef` |
| The Finishing Knot · design Relic | Latchback · Crypt | 10 and Echo Shell | A · L01 | `crypt` |
| The Orchard's Address · design Relic | Trestle · Vault III | 10 and Shed Tine | B · L06 | `vault3_trestle` |
| The Ninth Tug · design Relic | Nine-Tugs · Ice Citadel | 10 and Brass Milk-Tooth | C · L07 | `ice_print_home` |
| A Light Left In · design Relic | Madam All-Here · Pagoda | 10 and Fourth Seal | C · L08 | `great_roll_settled` |
| Heat for Number Nine · design Relic | Old Hob · Shoe Yard | 10 and Crooked Rivet | D · L10 | `meta_frostspire_cinderreach` |
| A Chair for One · design Relic | Vellumwake · Drifting School | 10 and Keel Glass | D · L11 | `frontier_dungeons_clear` |
| Supper Held · design Relic | The Sunday Hand · Foundry | 10 and Blank Press Tin | D · L12 | `sunday_hand_supper` |
| One Hour of Terrible Fiddle · design Relic | Len · Hour Rooms | 10 and Released Call Tab | E · L13 | `frontier_dungeons_clear` |
| Clapper-Ring of Stillness · live Epic | Bell-Archon · Belfry | 6 · Lv 24 · stands 4 or 7 · `chase/ring_stillness` | A · L03 | `resonance` |
| Bark Sun · live Epic | Trestle · Vault III story. Thorn-Wisp supplies the braid. | 6 and 5 Sap Braid · Lv 45 · stands 5 or 9 · `chase/offhand_bark_sun` | B · L06 | `briar_thorn` |

## Counter labels and stable doors

### Fifteen things in the workshop

Keep each line under its [own catalog name](../../crates/server-db/src/workshop.rs). The two Resonance chest materials can stand in for ordinary pearl and amber once those stocks run out. Keep the keys, tonics and token out of every outfit.

| Counter label | What the keeper has written underneath |
|---|---|
| Meadow Down | *The mother bird wants it back. She has been very clear about this.* |
| Bridge Bell | *Fitted to a seed cart so the farmer could count his rows from bed.* |
| Dew Filament | *Wind it round your finger. By lunch it has gone, and your finger is clean.* |
| Echo Shell | *Hold it to your ear. Be polite. It is doing the same to you.* |
| Tally Brass | *Off a retired Warden. One family used it as a doorbell for a hundred years.* |
| Muted Bronze | *Strike it as hard as you like. Somebody finally told it to rest.* |
| Reef Thread | *Hang it wet between two fingers. The sag will tell you where to step.* |
| Sap Braid | *Still sticky. The branch it came from has sent someone to ask how it's doing.* |
| Resonant Pearl | *It remembers the sound of the chest lid closing, and jumps a little every time.* |
| Chiming Amber | *There is an ant inside, mid-step. When it chimes, you would swear the foot moves.* |
| Silent Crypt Key | *Smells of old tool oil. Turns without a sound, which is frankly showing off.* |
| Bell Belfry Key | *Whichever pocket you put it in, that was the wrong pocket. Try your boot.* |
| Sun-Dew Field Tonic | *Stains the cork amber, then your tongue, then your reputation for sensible drinking.* |
| Saltleaf Tonic | *Leaves a tide line in the bottle. High water was about when you made that face.* |
| Boss Relic Token | *The notch is deep enough to count in mittens. Somebody counted in mittens.* |

### Three pegs and a red thread

**In the Guild Hall Armory.** The fitting mirror uses the twelve [old pattern names](../../crates/i18n/locales/en.ftl). The three pegs below it hold the clothes from a single rescue. Try each silhouette on. The quartermaster keeps a piece of thread between the reflections so a child can follow the same red stitch through all three.

- On the first peg a **Crested Helm** has a red cord tied through a hole above the ear. The **Runic Hammer** still has the little burr that cut it. Lay the **Kite Shield** across the gap. A strip is missing from the **Scout Cape**.
- A red stitch replaces one pearl on the **Astral Crown**. The **Astral Staff** has a ferryman's depth marks up the shaft. On the **Brass Astrolabe** the cord points down. The inside of the **Guild Mantle** has dried in the shape of a pair of small shoulders.
- A **Ranger Hood** hangs low on the last peg. The **Crescent Blade** is blunt from cutting rope. Someone boiled the red thread in a **Herb Cauldron** before using it. One strap on the **Rune Pack** has been shortened by half. In the pocket is a drawing of two very tall people and a small one with a red ear.

Pattern names describe appearances. A matching name on a piece of equipment keeps its own inventory ID and history.

**Six permanent lessons.** The Valdoria Sun-Charm warms first on the side closest to a loaded rail. The Masterwork Bell-Crest has one tooth left rough for a gloved thumb. A Solmere Tide-Charm bears the water stain of its maker's wrist. The Astral Prism Lens makes a reflected stair shine a moment after the real one. An Aethelwood Amber-Charm encloses a single misplaced ant. The Living Briar Crown blooms on the side facing the orchard. Keep these out of the equipment count.

The Practice Mallet, Reed Rod, Ferry Knife and Pier Board bear the same scratched instruction. *Bring the boat back.*

**At the stable.** A Sun Strider steals the first patch of light on the mainland. A Reef Skimmer knows the way home after *A Boatful of Stars*. The Winged Sky-Drake, *Sky Drake* in the registry, opens after the Act I Belfry finale. It likes to put its head under the west rail to hear the other hand. Ride the open mainland. Go on foot in the shrine, on the island, in combat and through dungeon doors.

[Trace the voyage and find the fifteen inscriptions](04_CHRONICLE_OF_THE_SEVEN_TOLLS.md) · [Look up the game bindings](05_LORE_TO_GAME_INTEGRATION_GUIDE.md)
