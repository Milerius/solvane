# Bellwake | Classes, character creation and the living Free World

**Design proposal for approval · M1 and M2 · Tactical Realm**

The sea hangs over Bellwake. Every six minutes it draws a breath. Laundry lifts off the lines, the fish market opens its roof and a small whale gets tangled in the town's washing. Two strangers can meet at opposite ends of a clothesline and set it free.

**Build one block of Bellwake first.** Give it eight playable trades, a walkable laundry, a shared rescue and a room above the shop. Use painted isometric maps and layered 2D characters. Let a guest make someone recognizable, meet a friend and bring home a souvenir before asking either player to fight.

This would move a small part of the [M4 social hub](../../ROADMAP.md) into M1 and early M2. Keep M1 identity and five-language support. Start the planned three-class combat expansion only after the plaza passes a two-player playtest. The other five kits are designs for preview and later production. All costs, limits and performance targets below are proposals unless identified as M0 measurements.

[Classes](#eight-trades-under-the-sea) · [Creator](#character-creation-at-the-fitting-window) · [Free World](#a-neighborhood-worth-walking) · [Network budget](#server-ownership-and-the-cost-of-a-full-square) · [Art](#art-direction-for-bellwake) · [Playtests](#approval-and-playtest-plan)

## The first visit

| Time after arrival | What the player does | What changes for someone else |
|---|---|---|
| 0:00 | Click a runaway sock or walk up to it. It clings to the class prop. | Another player can point to the matching sock on a shop sign. |
| 0:20 | Walk through the laundry door. Match the sock to one of three embroidered shapes. | The matching shutter opens onto the square. A neighbor can see the clue inside. |
| 1:00 | Pick a pin from the cork tree. Pin a scrap of cloth to a drying line. | The scrap carries the player's accent dye and class stitch. A stranger can add a tail. |
| Next updraft | Wind a winch to free the whale. Ride the line back down. | Everyone sees the same patchwork sail lift the whale. Any two neighbors can take a paired bow. |
| On the way out | Hang a miniature of the sail over the bed upstairs. | Invite a friend in. Pull the bedside cord to replay the little whale's flight. |

The square works between rescues. A visitor who has one minute can still find the sock, open the shutter and collect a stitch. No quest acceptance, combat level or scheduled group required.

## Eight trades under the sea

The class picker asks **“What would you like to do?”** Focus a verb to see the street greeting followed by the signature grid move. The order below also assigns stable class IDs.

| ID | Class | Pick this if you want to… | Read at a glance | Street action |
|---|---|---|---|---|
| 0 | Keelbell | Bank an enemy around a corner | Wide brass diving bell | Ring a mooring post |
| 1 | Pleat | Fold two distant squares together | Triangular envelope cape | Send a paper gull |
| 2 | Saffron | Put the healer's tools in a friend's hands | Steaming pot on a tall fork | Share a bowl |
| 3 | Kilncall | Walk two bodies with one set of feet | Round kiln pack and long-legged clay bird | Whistle a duet |
| 4 | Calico | Print a trap in layers | Horizontal roller and square cuffs | Stamp a pennant |
| 5 | Silverplate | Photograph where a fight will happen | Box camera under a black sail | Stage a portrait |
| 6 | Sheartail | Cut someone by running past them | Split scissor blades trailing low | Trim a ribbon |
| 7 | Tollcrow | Make a rival choose which action to tax | Beaked visor and a high fan of tickets | Punch a keepsake ticket |

### How to read the kits

Use the M0 [starter arena](../../crates/sim-core/src/lib.rs), coordinates 0 through 6, pillars at (3,2), (2,4) and (4,4). Budget **6 action points (AP) and 3 movement points (MP)** per turn. The examples below use practice targets placed for each lesson. Damage and healing are raw HP, before shields or the maximum HP cap. The examples use the base kits. Equip one optional path at a time for free at the laundry mirror.

- **Cost** uses A for AP and M for MP. Omitted costs are zero. Cast each spell once per turn unless specified. Walking one open cardinal cell costs 1 MP. Spells that move a unit pay only their listed costs.
- **Range** is inclusive Manhattan distance from the caster unless an origin is named. Line means same row or column. **Clear** checks line of sight (LoS) against pillars from the stated origin. **Arc** ignores intervening cover. **Self** needs no sight check. Every destination stays on the board and off pillars. Empty means unoccupied, with no other prop or floor effect.
- **Push and pull** follow the cast line, stop at an obstruction and never pass through a unit. A swap exchanges two occupied cells. Adjacent means four sides. A ring means the eight surrounding squares. Allies include the caster unless specified. A hit damages an enemy. A shield absorbs damage until the start of its recipient's next turn.
- **Timing** applies AP and MP adjustments after the next refill, for that turn only. Cap the net gain or loss at 1 AP and 2 MP. A spell describes any immediate exception. A floor effect checks entry on each step, including forced steps. A teleport checks only its landing. Resolve ties by ascending unit ID. No automatic effect recursively triggers itself.
- **Preview** shows legal cells, the complete path, the final square, costs and delayed effects before confirmation. Invalid targets cost nothing. These are proposed rules for the future shared simulation. M0 currently offers three generic spells and destination-based moves.

### 0 · Keelbell | Collision defender

A squat pilot walks under an inverted ship's bell. Two cork shoes stick out. The clapper swings sideways just before impact.

**Bank shot.** The first time your push would drive an enemy into a solid object, unit or board edge, deal 8 more damage. Turn the unused distance, including the blocked step, left or right at your choice. A second obstruction ends the push. The preview draws both exits. A rival can stand out of line or break your post.

**Paths.** *Foundry* adds 8 collision damage. *Breakwater* gives the nearest ally within two cells of the collision 12 shield. *Shipyard* lets two posts coexist.

| Spell | Cost | Range | LoS | Effect and use |
|---|---|---|---|---|
| Mooring | 1A | 1-3 | Clear | Plant a solid 12 HP post on empty ground. It replaces your old post and lasts through your next turn. Make a wall behind a target. |
| Launch | 2A | 1-2 line | Clear | Hit for 16 and push 2. Bank the second step around a post. |
| Dredge | 2A 1M | 2-4 line | Clear | Hit for 12 and pull 2. Bring a distant target into Launch range. |
| Change Berth | 2A | 1 | Clear | Swap with another ally and give them 18 shield. Take their place at the front. |
| Sound the Hull | 3A | 1-4 | Clear | Shatter one of your posts. Hit enemies in its ring for 24, including a foe banked diagonally behind it. |
| Cork Lining | 1A 1M | 0-2 | Clear | Give an ally 8 shield, doubled beside your post. Cast before shattering it. |

**Try it.** Stand at (1,3), enemy at (2,3). Mooring at (4,3), Launch through (3,3), turn toward (3,4), then Sound the Hull. Spend 6 AP for 48 damage. The other exit runs into the pillar at (3,2). Show the stop at (3,3) before the player commits.

**In town.** Sit down inside the bell, leaving just the shoes visible. Tap a bollard to hear its pitch. Two players ringing matching bollards make crabs march in step.

### 1 · Pleat | Postal engineer

A narrow courier wears a triangular cape with a wax button the size of a dinner plate. In profile the whole body folds into an envelope.

**Dog-ears.** Two folded corners form a public passage. The first unit each turn to enter either corner exits at the other and ends that movement. An occupied exit leaves the entrant on the near corner and preserves the crossing. Any team can use it. A glowing seam goes slack when spent. Both corners vanish at the end of your next turn after pairing.

**Paths.** *Parcel* adds 10 damage to Air Mail on a successful crossing. *Ferry* grants 14 shield to a friendly traveler. *Redirection* lets you shift one corner one empty step at the start of your turn.

| Spell | Cost | Range | LoS | Effect and use |
|---|---|---|---|---|
| Dog-ear | 1A | 1-4 | Arc | Fold an empty cell. Cast twice per turn. A third corner replaces the oldest. An unpaired corner expires at the end of your next turn. Keep corners at least two cells apart. |
| Air Mail | 2A | 1-3 line | Clear | Hit for 14 and push 1. Post an enemy through a nearby fold. |
| Wax Seal | 2A | 0-1 from either corner | Arc | Hit one enemy for 20 or shield one ally for 16. Reach the far side of cover after a crossing. |
| Special Delivery | 2A 1M | 0-3 | Clear | Move a willing ally onto an unoccupied corner adjacent to them. Preview the exit and require an unused crossing. |
| Letter Opener | 3A | 1-3 line from a corner | Clear | Fire from the chosen corner. Hit the first enemy on the line for 30. Angle around a pillar. |
| Return to Sender | 1A | 0 | Self | Close both folds. Give the last friendly traveler this turn 1 MP at their next refill. Close an exposed shortcut. |

**Try it.** From (1,3) fold (3,3) and (5,3). Air Mail an enemy from (2,3) into (3,3). Wax Seal hits them at (5,3) for a total of 34 damage in 6 AP. They now have a way back if you leave the passage open.

**In town.** An idle Pleat folds discarded notices into gulls. Choose a nearby friend's wave to send a gull back. It lands on their shoulder and unfolds into the same wave icon.

### 2 · Saffron | Traveling kitchen

A long-legged cook balances a stockpot on a fork taller than their head. Steam sketches the last face they fed.

**Pass the pot.** Start with three servings on your back, maximum three. Once during their own turn the carrier can hand the pot to an adjacent ally for free. At the end of the carrier's turn, if hurt, they eat one available serving to heal 12. The cook can spend that same food on spells. A fallen carrier returns the pot to the cook. Keep the carrier beyond the cook's reach to deny Second Helping.

**Paths.** *Pepper* adds 6 damage per serving to Boil Over. *Comfort* makes the automatic meal heal 20. *Picnic* allows the free handoff over two cells.

| Spell | Cost | Range | LoS | Effect and use |
|---|---|---|---|---|
| Long Spoon | 1A 1M | 1-4 | Clear | Send the pot to another ally. Heal the previous carrier for 8. Choose the center of your next cast. |
| Second Helping | 2A + 1 serving | 0-3 | Clear | Heal the carrier for 22. Keep one serving for their automatic meal. |
| Steam Bun | 2A + 1 serving | 0-2 from pot | Arc | Give an ally 18 shield and 1 MP next turn. Help them reach the next handoff. |
| Lid Hook | 2A | 1-3 line | Clear | Hit for 16, pull 1 and add one serving. Draw a foe beside the pot. |
| Boil Over | 3A + all servings, minimum 1 | 0 from pot | Arc | Hit enemies in the pot's ring for 12 plus 8 per serving. The carrier loses dinner. |
| Fine Chop | 1A | 1 | Clear | Hit for 10 and add one serving. Cook again after emptying the pot. |

**Try it.** From (1,3), send the pot by Long Spoon to a surrounded friend at (4,3). Give them Steam Bun, then Boil Over. Spend 6 AP and 1 MP to shield them and hit each enemy in the ring for 28. If they are badly hurt, swap the blast for Second Helping and leave one serving for later.

**In town.** Taste the steam, pull a face, then offer a bowl. A seated stranger who accepts gets the other half of a two-person soup animation. The bowl works across a table.

### 3 · Kilncall | Two-body skirmisher

A hunched potter with a round kiln backpack is followed by Pip, a glazed wading bird with absurdly long legs. Both lift the same foot.

**Follow my feet.** Start without Pip. Once fired, the bird has 18 HP, occupies one cell and takes no independent turn. After each ordinary step you take, Pip attempts the same direction from its own cell. A blocked step is lost. Swaps and forced motion play no tune. You can deliberately walk Pip against a wall to change your spacing. Opponents can break the bird.

**Paths.** *Porcelain* gives Pip 16 more HP. *Whistle* extends Beak Tap by one cell. *Raku* leaves a hot print when Pip shatters, hitting the first enemy entering that square for 16 before your next turn ends.

| Spell | Cost | Range | LoS | Effect and use |
|---|---|---|---|---|
| Fire Pip | 2A | 1-3 | Clear | Form Pip on an empty cell if absent. Set up two parallel lanes. |
| Beak Tap | 1A | 1 from Pip | Clear | Pip hits for 14. Walk it to the far side of a target first. |
| Crosswhistle | 2A | 1-5 to Pip | Arc | Swap with Pip. Escape a pocket or put the bird in the blast zone. |
| Slip Glaze | 2A | 0-2 from Pip | Clear | Shield an ally for 14. Also shield Pip for 8 if it was a different target. |
| Kiln Pop | 3A | 1-6 to Pip | Arc | Shatter Pip. Hit its ring for 28. Sacrifice your second body for an immediate finish. |
| Two Notes | 3A | 1-4 | Clear | Hit for 20. Add 14 if Pip is adjacent to that enemy. Still works when the bird is gone. |

**Try it.** Start at (1,3), fire Pip at (3,3), walk east once. You reach (2,3) while Pip reaches (4,3). Beak Tap and Two Notes on (5,3) deal 48 for a total of 6 AP and 1 MP. Keeping Pip alive preserves the threat.

**In town.** Pip copies a short footwork sequence, then invents a wrong last step. Whistle at a ceramic drainpipe and the bird answers from the roof. Other players can join with the universal clap.

### 4 · Calico | Textile trapper

A short, square printer carries a roller wider than their arm span. Broad sleeves unroll into strips of patterned cloth. Every trap is a readable print, even in grayscale.

**Wet ink.** Keep two printed squares, each with up to two different patterns. Print on empty ground or add a new pattern to your own unoccupied print. Fresh layers arm at the end of your turn. The first enemy to enter consumes the dry layers together. Wet layers stay behind. Prints wash out at the end of your next turn. A rival can see the safe route or spend a summon clearing it.

**Paths.** *Thistle* adds 8 damage to a double print. *Indigo* spreads the MP penalty to enemies adjacent to the triggering unit. *Patchwork* allows a third printed square.

| Spell | Cost | Range | LoS | Effect and use |
|---|---|---|---|---|
| Briar Block | 2A | 1-4 | Arc | Print barbs that hit for 22. Put them on the shortest path through cover. |
| Herringbone | 1A | 1-4 | Arc | Print chevrons that cost the entrant 2 MP at next refill. Layer over barbs. |
| Hot Iron | 1A 1M | 1-3 | Clear | Dry all layers on one print immediately. Prepare a push this turn. |
| Roller Rush | 2A | 1-2 line | Clear | Hit for 16 and push 1. Feed the target into a dry print. |
| Peel Back | 1A | 1-4 | Arc | Shift one print to an adjacent empty cell, preserving its layers and expiry. Move a trap a rival avoided. |
| Rag Market | 3A | 1-5 | Clear | Consume a dry print. Hit each enemy in its ring for 14 per dry layer. Catch a rival walking around the pattern. |

**Try it.** At (1,3) stamp Briar Block and Herringbone on (3,3), iron them, then roll an enemy from (2,3) onto the print. Spend 6 AP and 1 MP for 38 damage and a 2 MP penalty. Skip the iron to leave a trap for the return journey.

**In town.** Unroll a sleeve to catch falling leaves. Stamp a chosen motif on a drying pennant. A neighbor can overprint a second motif, revealing a tiny animal in the overlap.

### 5 · Silverplate | Delayed artillery and rescue

A tall photographer ducks under a black focusing cloth. A square brass lens floats at eye height. A white paper frame stays on the ground after a shot.

**Negative.** The first exposure spell each turn records its target square and shape. At the start of your next turn it fires once at half strength, even if you moved or lost sight. The image follows the floor. Enemies can leave it, allies can step into it. Elimination cancels the image. Only the three spells marked exposure can be recorded.

**Paths.** *Noon* raises the second Flash to 24. *Sepia* makes the second Soft Focus also shield for 12. *Panorama* lets Reframe move the image two cardinal steps.

| Spell | Cost | Range | LoS | Effect and use |
|---|---|---|---|---|
| Flash | 3A | 1-5 | Clear | Exposure. Hit the enemy on a chosen cell for 32. Leave a second shot on a narrow exit. |
| Soft Focus | 2A | 0-4 | Clear | Exposure. Heal an ally on the cell for 20. Another ally can take the second heal. |
| Light Leak | 2A | 1-3 | Arc | Exposure. Hit enemies on a cell and its four neighbors for 12. Frame both sides of cover. |
| Reframe | 1A 1M | 1 from image | Arc | Slide the pending image one cardinal cell onto open terrain, occupied or vacant. Aim at the escape route. |
| Tripod | 2A | 1-4 | Clear | Hit for 12 and reduce next refill by 2 MP. Limit where the target can leave the picture. |
| Darkroom | 1A + image | 0 | Self | Develop the pending half-strength effect now and clear the frame. No second recording this turn. |

**Try it.** From (1,3), Flash and Tripod a runner at (4,3). Spend your last AP on Darkroom for 60 immediate damage in 6 AP. Or spend it and 1 MP on Reframe to cover (5,3), their only eastward step. Both players see the future hit.

**In town.** Set a cardboard frame on a scenic spot. Players who step inside can opt into a synchronized shutter pose. The resulting postcard is a local rendering of those avatars, with names hidden and no automatic upload.

### 6 · Sheartail | Corner-running duelist

A low sprinter trails two long blades like the open tail of a swallow. At a sharp turn the blades close with a single audible snip.

**Cut the corner.** Two consecutive perpendicular walking steps trace three corners of a square. If an enemy occupies the fourth, tag it with a loose thread until this turn ends. Keep one thread. A new tag replaces the previous one. Other actions break the step sequence. Spend the thread on a finish or an escape. Walls that deny the bend protect a rival.

**Paths.** *Satin* adds 8 to the threaded finish. *Selvedge* lets Cut Loose take a nearby ally one step along behind you. *Fringe* lets you keep threads on two distinct enemies.

| Spell | Cost | Range | LoS | Effect and use |
|---|---|---|---|---|
| Tailor's Bite | 3A | 1 | Clear | Hit for 24. Consume a thread on the target for 16 more. Finish beside the fourth corner. |
| Running Stitch | 2A | 1-3 line | Clear | Hit for 16. If threaded, pull 1 and keep the thread for Bite. |
| Cut Loose | 1A + thread | 1-3 from caster | Arc | Leap to an empty cell. Cash in the tag to clear a wall instead of striking. |
| Long Stride | 1A | 0 | Self | Recover 1 spent MP immediately, up to 3. Start a fresh bend after a detour. |
| Hem Guard | 1A 1M | 0 | Self | Gain 10 shield, or 18 if a threaded enemy is adjacent. Guard before consuming the thread. |
| Open Scissors | 2A | 1 line | Clear | Hit for 16 and both enemies flanking the target perpendicular to the cast for 10 each. Punish a crowded corner. |

**Try it.** From (1,3) walk to (1,2) then (2,2). The enemy on (2,3) gets a thread. Hem Guard, Tailor's Bite and Open Scissors spend 6 AP and all 3 MP including the walk. Gain 18 shield and deal 56 to the central target. Reverse the first two casts and lose 8 shield.

**In town.** Run a right angle and the blades trim a curled ribbon in the accent color. Stand still to cut paper silhouettes of nearby architecture. Collect the three roof shapes for a window mobile.

### 7 · Tollcrow | Action broker

A bent toll collector peers past a long beaked visor. A fan of numbered tickets sticks up above one shoulder. A punched hole in a ticket means the debt is paid.

**Declare the toll.** Post one visible condition on one enemy until their next turn ends. The first matching action resolves, then the enemy loses 1 remaining AP and you gain one stamp. You can hold two stamps. If they have no AP left, the toll expires unpaid. They can avoid the tax by changing order. Start with zero stamps. A full book prevents posting or collecting a toll. A target can pay at most one toll per turn across all collectors.

**Paths.** *Customs* adds 8 damage when a toll is paid. *Mutual Aid* adds 14 shield to Rebate. *Pawnbroker* raises the book to three stamps and lets Foreclosure spend one extra for 10 damage.

| Spell | Cost | Range | LoS | Effect and use |
|---|---|---|---|---|
| Foot Toll | 1A | 1-4 | Clear | Tax the first voluntary walking step. Encourage a rival to cast in place. |
| Second Notice | 1A | 1-4 | Clear | Tax the second spell cast. Choose this or Foot Toll once per turn. Make a cheap opening costly. |
| Perforate | 2A | 1-4 | Clear | Hit for 18, or 24 if the target carries your toll. Collect value even if they stay still. |
| Advance | 1A 1M | 0 | Self | Borrow one stamp for 1 AP from your next refill. Requires an open slot and no outstanding loan. |
| Rebate | 2A + 1 stamp | 1-4 | Arc | Grant another ally 1 AP next turn. Lend a finisher across cover. |
| Foreclosure | 3A + 1 stamp | 1-3 line | Clear | Hit for 30 and push 2. Forced movement never pays Foot Toll. Make the walk back expensive. |

**Try it.** At (1,3), put Foot Toll on a melee rival at (2,3), take an Advance and use Foreclosure. Spend 5 AP and 1 MP. They land at (4,3). If they walk back with AP left, you can Rebate the stamp next turn. If they hold position, you still owe the loan.

**In town.** Idle by counting tickets with the beak. Offer a souvenir ride ticket to a friend. Punching both halves together triggers a tiny parade of paper passengers along the nearest handrail.

### When the three M2 trial classes play together

On the same board, give a practice dummy at (2,3) 140 HP and no shield. Let the three allies act in order before it moves.

1. Calico at (1,4) arcs both prints over the pillar onto (3,4) and ends the turn to dry them.
2. Keelbell at (1,3) banks the dummy around the post at (4,3) onto the print, then shatters the post. The dummy takes 48 from Keelbell and 22 from the briars. It has 70 HP and will refill with only 1 MP.
3. Saffron at (3,5) can spend three servings to hit for 36, leaving 34 HP. A wounded cook might keep the pot full and take the automatic meal instead.

Render the turn preview as three separate cues. First show the turn arrow, then the print cracking underfoot, then the pot lid rattling. The player should be able to point to the source of each hit with sound off.

## Character creation at the fitting window

The player stands in a shop window above the real square. A small inset always shows the avatar at street scale beside two other classes. The large view shows the hands, face and class prop. Keep the draft intact through language changes, backtracking, reconnects and sign-in. The final **Enter Bellwake** action is the only save.

### Three ways through the same six decisions

| Mode | Who it serves | Interaction | Target to first walk |
|---|---|---|---|
| **Fitting Window** (recommended) | Curious first visit | Pick a trade, then turn pages beside a live model. Pin two looks and flip between them. Continue with defaults on any page. | Under 90 seconds |
| **Catch the Ferry** | Friend waiting in town | Pick one of three complete looks per class. Keep its pose and suggested district, type a name and watch a skippable three-second flourish. Revisit appearance at the laundry mirror. | Under 20 seconds |
| **Pattern Book** | Keyboard, screen reader, low motion or slow connection | One labeled form in the same order, named swatches, static front and back, text descriptions of each turn and an optional step button. Announce changes once on selection. | No timed steps, playable without animation |

1. **Class showcase.** Show the eight verbs and black silhouettes first. Focus reveals one street loop, a difficulty cue and the signature tactical decision. Compare two classes side by side. A guest can experiment before linking an account.
2. **Silhouette, face, hair, headgear.** Pick from two body cuts within the class outline, six faces, eight hairstyles including shaved, and four headgear options including bare. Turn in eight directions. A hat swaps in its trimmed hair layer without deleting the hairstyle. The bell, cape, pot or other class landmark always survives. All cuts share one footprint.
3. **Four dye zones.** Pick Skin, Hair, Primary cloth and Accent/Energy in that order. Offer 32 named skin swatches and 64 each for the other three channels. Each swatch selects a painted shadow, midtone and highlight ramp. Lock individual zones, shuffle the rest, undo, then toggle noon, lamp light and grayscale. A striped frame warns when adjacent ramps merge. Team, danger and interactable outlines stay independent of dye.
4. **Idle pose, voice and emote.** Choose Rest, Ready or Showboat. Preview silent, hum, chirp or chuckle at a separate volume. Pin wave, bow, clap or the class greeting. Show a caption and a still key pose for each. A tap plays the sound once. Standing in a crowd never autoplays 200 voices.
5. **Name and starting district.** Ask for a display name, then choose Peg Market for a puzzle or Ferry Steps to find friends. Both walks meet at the laundry in under 20 seconds. A friend's invitation preselects their map copy if it has space. Trim the name and retain the M0 rule of 1 to 20 Unicode scalar values with no control characters. Show errors inline. Duplicate display names are fine. Select friends by character identity.
6. **Live spell and animation preview.** The shop floor flips to the practice board. Dress the full sequence in the chosen dyes. Pause on the decision, try the other branch, scrub back or skip. Show AP, MP and the outcome as text. For example, step through Calico's dry print and wet print side by side. Then show the arrival greeting at street scale. Enter once to persist and walk out in that same outfit.

In M1 the preview uses authored, reversible cell and animation cues for the eight example turns. Label it **Preview**. A choice selects a rehearsed branch and grants no rewards. Replace each script with the shared rules as its kit becomes playable. Keep street class changes free at the mirror while any class is preview-only. Never strand a saved character outside the three-class combat trial. Let them borrow any trial kit with its matching trial costume for that visit.

**Browser behavior.** Fetch the selected rig first. Show a still cutout until it arrives. On narrow screens pin the model above one scrollable panel. Use visible focus, arrow keys, Enter, Back, 44 px tap targets and text equivalents for drag and hover. Keep input focus through locale changes and respect text composition when submitting names. All labels, errors, emote captions and preview cues ship together in EN, FR, ES, PT and JA. Guest upgrade keeps the same character and room.

### The appearance contract

Proposed value types for [kernel](../../crates/kernel/src/lib.rs). They contain only branded byte IDs and palette indices. The client owns artwork. The server checks entitlements and allowed combinations. The codec belongs in [proto](../../crates/proto/src/lib.rs).

```rust
#[repr(transparent)]
pub struct ClassId(pub u8);

#[repr(transparent)]
pub struct PoseId(pub u8);

#[repr(C)]
pub struct DyePalette {
    pub skin: u8,
    pub hair: u8,
    pub primary: u8,
    pub accent: u8,
}

#[repr(C)]
pub struct CharacterAppearance {
    pub class: ClassId,
    pub body: u8,
    pub face: u8,
    pub hair: u8,
    pub headgear: u8,
    pub dyes: DyePalette,
    pub pose: PoseId,
    pub voice: u8,
    pub greeting: u8,
}
```

| Byte offsets | Meaning | Valid indices in the first catalog |
|---|---|---|
| 0 | Class | 0 to 7 in roster order |
| 1, 2, 3, 4 | Body, face, hair mesh or layer, headgear | 0 to 1, 0 to 5, 0 to 7, 0 to 3 |
| 5, 6, 7, 8 | Skin, hair, primary, accent ramps | 0 to 31, then 0 to 63 each |
| 9, 10, 11 | Pose, voice, greeting | 0 to 2, 0 to 3, 0 to 3 in picker order |

**Exactly 12 bytes** per appearance. Write each field in table order as one octet into a fixed 12-byte array. No length, tag, padding, strings, floats or native memory copy inside the record. Example in hex for a Calico in Ready pose with silent voice and clap greeting is `04 01 02 03 00 06 0C 19 2A 01 00 02`. Keep palette indices stable. Negotiate the catalog revision on join. Reject unknown indices and stale catalogs with a localized reason and preserve the draft.

Send appearance on entry, a committed change or resynchronization. **200 looks cost 2,400 bytes** before identity and framing. A roster message with a 4-byte header (type, two-byte map epoch, count) plus slot (1), CharId (8) and appearance (12) per entry costs **4,204 bytes** for 200. Send names separately on first interest and cache by CharId. Keep account, district, animation phase and event state out of the look.

The create intent carries a request ID, appearance, name and district choice. Validate ownership and catalog, allocate the CharId and persist the character once per account and request ID. Retrying after a lost reply returns the same character. Guest linking preserves that binding. A rejected rename keeps the look and focuses the name field.

## A neighborhood worth walking

### Choose rooms the size of a painted view

| Structure | Strongest reason to use it | Cost for this first release |
|---|---|---|
| **Screen-by-screen isometric maps** (Dofus reference) | An arch, shop door or quay edge gives a natural point to change interest sets. One plate, walk mask and bounded roster per view. | Frequent cuts can separate friends. Show destination portraits and prefetch the next view. |
| Larger seamless districts (Wakfu reference) | Follow a crowd or a parade without crossing a loading seam. | Neighbor subscriptions, streaming, occlusion and continuous ownership boundaries all need solving together. Dense gatherings still need a cap. |
| Shared harbor and sail-to-islands (Waven reference) | An island makes an inexpensive independent party destination. | Travel selection interrupts discovery on foot. The social harbor remains the hardest room to scale. Save ferries for excursions. |

**Choose the first structure.** Draw the adjoining street through every exit. Let the player walk across a threshold with the destination already in view. Keep the first neighborhood under one process and one authority for transitions.

```text
Peg Market  <---->  Line Square  <---->  Ferry Steps
                         |
                   Public Laundry
                         |
                  Your room upstairs
```

- **Walking.** Click or tap a floor diamond for a dotted route. Hold WASD relative to the screen to take over immediately. Use one shared walk mask, fixed neighbor order and equal speed in all directions. Aim for four floor cells per second. Show heel lift and destination feedback on the next frame. Predict the local walk, reconcile from acknowledged inputs and ease small corrections over 100 ms. Snap at a door or invalid crossing. Other players never body-block a doorway.
- **Interiors.** Walk through the laundry's open arch. The awning fades, the exterior subscription ends and the floor continues inside. Walk behind hanging sheets, climb stairs and sit on the windowsill. Use matching entry anchors on return. Carry the opened shutter state between the two views. If a transfer fails, keep the player on the original threshold.
- **Finding friends.** A friend pin shows their current district, copy and next exit with consent. Choose Follow to route to that exit. If the copy is full, offer a shared quieter one. On arrival, highlight the friend's actual silhouette and dyes. A greeting wheel sends a five-second speech bubble such as “Over here!” or “One more hand?” as a localized phrase ID. Allow one every two seconds, mute per player and show captions in a scrollback. Save unrestricted chat for M4.
- **Harvest.** Each player can pick a cork pin and a strand of sailgrass once per node per tide. Nodes bend under the first hand and retain a pale outline for anyone still eligible. Spend both to sew a patterned tail, or use the free plain scraps by the winch. Materials expire with the tide. A player arriving late can always help.
- **Secrets.** The sock teaches shape matching. Its shutter reveals a sequence of three knots. Repeat it on the quay ropes to open a drawer containing a brass moth. Clues use silhouettes, short labels and optional sound. A friend can call the sequence from upstairs or a solo player can pin it to the notebook. Collect three moth designs across the maps to light a bedside lantern.
- **Sanctuary.** The upstairs room starts with a bed, three display hooks and a window facing the square. Save a sail miniature, a moth and a class keepsake in those hooks. Invite up to three guests with revocable visit permission. Only the owner rearranges objects. Visitors can ring the replay cord. Everyone can earn every collectible using a common interaction, regardless of class.

### The six-minute rescue

| Time in cycle | Shared state | What a late arrival can do |
|---|---|---|
| 0:00 to 4:30 | Drying lines fill with the latest eight patches on each of three lines. Keep earlier contributions in the participation set. | Pin a scrap or add a tail to another player's patch. |
| 4:30 to 5:00 | Shadows of fish cross the cobbles. The whale catches on the washing. Three winches show matching knot symbols. | Follow the nearest moving shadow or the captioned arrow. |
| 5:00 to 5:45 | Players wind any unfinished winch. Three seconds of work locks one knot. Progress persists when a helper leaves. | Finish all three alone or work simultaneously. Once locked, tug the release cord to join the launch. |
| 5:45 to 6:00 | With three locks, the patchwork sail lifts the whale. Otherwise the laundry crew cuts the lines and the whale swims off trailing a sock. | Bow with a neighbor and watch the outcome. Contributors keep a stitch either way. |

The room owns the cycle, knot progress and the last eight patches per line. Broadcast the start tick and state changes. Reconstruct flapping cloth locally. A successful contributor takes home a miniature using the last visible motifs and their own accent. Store one design per motif in a collection, with one displayed at a time. Repeating a cycle fills missing patterns. A duplicate claim for the same character and cycle returns the same result. The event grants no combat power or tradeable currency.

## Server ownership and the cost of a full square

[M0 shares one hero across joined sockets](../adr/ADR-0002-starter-room-sessions.md). Preserve that arena as a separate mode. The Free World needs one authorized character per controlling session. A reconnect replaces the old control lease and gets a fresh roster and baseline. A client can request a destination, a greeting or a harvest. It cannot grant itself a position, patch or collectible.

- **One writer.** A zone reactor owns the neighborhood's in-memory room worlds and membership. Use the transition `Outside -> Entering -> Present -> Crossing -> Present`. Validate the door, access and capacity before moving membership in one actor turn. On failure stay in the old room. Publish a new map epoch and baseline on success. Ignore stale epochs. Defer cross-process transfers to the M3 lease model.
- **Rules and transport.** Put fixed-point coordinates and IDs in kernel, pure scalar operations in sim-math and deterministic stepping and interaction checks in sim-core. Keep clocks, sockets, session ownership and persistence outside the simulation. The server validates typed `proto::ClientIntent` values and returns an interest-filtered Free World `ServerSnapshot` in a proposed new envelope variant. The existing v1 [protocol](../../crates/proto/src/lib.rs) sends combat snapshots. Negotiate a new version for these layouts.
- **Backpressure.** Keep per-socket monotonic request sequences, including rejected requests. Bound input and output queues. Coalesce unsent movement by epoch and slot, preserving the latest absolute sample. Flush the old slot's samples before announcing a replacement. Retain ordered roster, door and reward messages. Disconnect a persistently slow reader and rebuild from a baseline on rejoin. Never wait on a socket or database inside the tick.
- **Visibility.** Cap each public map copy at 224 players. At 10 Hz, group players into buckets of 8 × 8 floor cells. Give up to 32 nearby peers fast updates, reserving room for visible friends. Fill from neighboring buckets in stable slot order. Update remaining visible peers at 2 Hz. Rotate the five slow groups by slot. Show all 224 custom looks. Hide distant nameplates and reduce their idle animation rate.
- **O(N) scaling.** Keep a bounded list per bucket, with at most 224 slots across a map. Inspect at most nine buckets per viewer. Never scan a global player list per recipient. Dense rooms still do pairwise work within the fixed cap. For room populations `nᵢ <= 224`, the total candidate bound is `sum(nᵢ²) <= 224 N`. New copies keep total work linear in connected players. Removing the cap would break that argument.

### A reproducible 100-player budget

Assume one populated square, no joins or exits, all 100 walking for one second, the same 32 fast peers per viewer and 67 slow peers throughout. Every sample changes. Send a delta list of changed slots with absolute positions so a missed intermediate sample needs no baseline chain. Interpolate nearby peers one sample behind. For distant walkers, interpolate between the slower samples and refresh immediately when promoted.

Specify this as a v2 wire contract. For movement, use one postcard envelope with one single-byte variant tag and fixed octet arrays for little-endian integer fields. Limit each movement list to 100 records so the count fits one encoded byte. A roster uses an explicit one-byte count and fixed entries. Count each tag and length once. Check the encoder against byte fixtures, including maximum sequence values. A default variable-width integer layout would change the budget.

| Item | Bytes | Fields |
|---|---:|---|
| Server snapshot header | 16 | Tag 1, map epoch 2, tick 4, recipient's last processed sequence 8, record count 1 |
| Movement record | 6 | Map slot 1, x 2, y 2, facing and gait 1. Coordinates use unsigned units of 1/64 cell. |
| Client walking intent | 14 | Version 2, sequence 8, intent tag 1, map epoch 2, direction or stop 1. Send on change, bounded at 10 per second. |
| Client click intent | 17 | Version 2, sequence 8, intent tag 1, map epoch 2, requested x and y 4. Replaces a walking intent at that input opportunity. |

One frame per server tick, including the owner's correction and acknowledgment. Use uncompressed binary WebSocket frames. In this busy case each server payload needs a 4-byte frame header and each masked client payload needs 6 bytes.

| Traffic in one second | Calculation | Per player | Across 100 players |
|---|---|---:|---:|
| Server payload | `10 × (16 + 6 × 33) + 2 × 6 × 67` | 2,944 B | 294,400 B |
| Server downlink including WebSocket | `2,944 + 10 × 4` | **2,984 B** | **298,400 B** |
| Client uplink including WebSocket, ten direction inputs | `10 × (14 + 6)` | 200 B | 20,000 B |
| Both directions including WebSocket | `2,984 + 200` | **3,184 B** | **318,400 B** |

Ten clicks cost 230 B/s upstream per player. Updating all 100 slots at 10 Hz would cost `10 × (16 + 600 + 4) = 6,200 B/s` down per viewer. The tiered schedule saves 3,216 B/s in this example. On quiet ticks omit unchanged peers. Send the final stopped pose. Measure names, joins, event messages, emotes, resyncs, TLS, TCP/IP and retransmissions separately. Validate this model against a packet capture during the crowd test.

## Art direction for Bellwake

Look down on a warm town under a moving teal ceiling. On the cobbles, a fish shadow swims across a patch of sunlight. Above it, loose shirt cuffs float straight up. Frame each trade in a dark stitched contour. Paint sky-blue reflections under the eaves. Those marks and the upward pull on loose objects should identify Bellwake even with the interface hidden.

Keep pale limestone and tea-stained paper underfoot, dark indigo at waist height and saturated dyes on silhouettes. Reserve mint diamonds for walking and amber hatching for interactions. A class prop must read at 48 px in solid black, with its name, particles and companion hidden. Preserve a bright rim on dark skin and a dark rim on pale cloth. Ground every foot with a short contact shadow.

### 1 · Painted 2.5D plates and layered 2D characters | Recommended

- **Build the street.** Block out the square in Blender 5.3.1 with one locked orthographic camera. Export pavement, roof cutaways, shadow guides and pivot markers. Paint over the bake. Hand-author a separate walk mask and per-object foot lines for stairs, rails and laundry. A player can pass behind a sheet without disappearing behind the whole building.
- **Build the cast.** Author torso, feet, rear and front arms, head, hair, hat and prop as jointed layers with hand-drawn extremes. Share foot timing across trades. Give each prop its own anticipation and follow-through. Draw five facing sets, mirror three and supply asymmetric exceptions for the lens and ticket fan. Save turntables and close-up heads for the fitting window.
- **Pack and draw.** Rasterize vector badges and masks with resvg. Trim and align painted layers with ImageMagick, preserving pivot offsets. Use oxipng for lossless masks and cwebp for opaque color plates. In a lean WebGL2 pass, sample a zone mask and a tone value to fetch one of four palette ramps per instance. Keep neutral ink separate. Depth-sort by foot line with slot as tie-breaker and batch consecutive atlas draws. Cache a single composited pose per distant idle avatar. In Canvas mode, cache tinted frames and lower distant motion first.
- **Cost.** A fixed camera lets an artist paint shadows directly onto the street. Turning the camera breaks the painting. Long hair, crossed arms and every new hat need authored overlap checks. Test the bell and the scissors on stairs before drawing the whole catalog.

### 2 · Full 3D cel-shaded dioramas and chibi rigs

Build modular stucco fronts, balconies and rigged short-limbed figures in Blender. Export sectioned `.glb` assets with shared skeletons, material masks and named prop sockets. Bake ambient shading. In the Rust client, prototype a small WebGL2 toon pass with two light bands, a rim and contact shadows. Test optional WebGPU shadows and quarter-turn camera rotation on the same square. Keep walk and door anchors independent of the meshes.

**Win.** A rotating camera reveals a laundry loft under the roof. One emote can turn through a full circle without extra drawings. **Cost.** Rotation exposes the backs of every set, requires new occlusion and picking tests, and changes how a silhouette reads. Skinning, asset loading and live shadows compete with 200 figures for frame time. Measure a crowd with shadows off and on before promising either setting.

### 3 · Painted 2.5D streets with live 3D heroes and props

Keep option 1's streets. Export the eight rigs, bell clappers, winches and whale from Blender as skinned or rigid `.glb` assets. Match the plate camera exactly. Render heroes with the same four palette ramps and a narrow ink rim. Use painted foreground masks and depth proxies to hide limbs behind railings. Rotate the hero freely in the creator and let them turn in place in town. Keep the street camera locked.

**Win.** The photographer can kneel, tip the camera and catch the moving sea light over a hand-painted floor. **Cost.** Two pipelines must agree on perspective, scale, shadows and every threshold. A bad mask cuts off Pip's legs. This still pays for mesh loading and skinning. Trial this option only if animation variants become the dominant cost in option 1.

### Why start with painted layers

The current [client](../../crates/client-web/Cargo.toml) uses Bevy ECS and Canvas. [ADR-0001](../adr/ADR-0001-workspace-and-guardrails.md) favors a lean renderer. The [M0 measurement](../tracker/bench-results.tsv) is 98,225 gzip bytes for WASM. The [current ratchet](../../ratchets.toml) is 400 KiB, leaving 311,375 bytes for **all** code growth. None of that measures textures, decode time or a crowded plaza.

Prove option 1 with 200 dyed figures in a single view of the laundry. Have a friend walk behind a sheet during the test. A 2048 × 2048 RGBA8 atlas costs 16 MiB decoded before mipmaps. Four such sheets already use 64 MiB. Start with a 64 MiB resident texture target for the square including masks, caches and plates. Load creator close-ups separately and release them on entry. Target at most 2 MiB of compressed art before the first walk. Record transfer, decoded residency and frame time independently. Cut distant frames and offscreen plates first. Keep the four dye zones and the class outline visible.

## Approval and playtest plan

**First playable cut.** Build the laundry doorway and one drying line. Put a Keelbell and a Pleat on opposite sides of the sheet. Let one pin a scrap, the other add a tail, then have both enter the shop and return. This tests ownership, recognizable customization, occlusion, a shared change and a door transition with two players and no new combat rules.

| Stage | Proposed scope | Evidence to advance |
|---|---|---|
| M1 fitting window | Guest and linked identity, five locales, eight street rigs, three creator modes, saved looks, the two-player doorway | Create, change language, link, reconnect and recover the same CharId and 12 bytes. One player cannot steer the other. Retry a save without a duplicate. |
| M1 plaza | Three connected public views, laundry interior, phrase bubbles, two harvests and the sock puzzle | Two guests find each other and finish the shutter puzzle in under three minutes without instructions. A keyboard-only visitor completes the same route. |
| M2 before combat | Rescue, upstairs rooms, collections and crowded-square test | A solo player completes a rescue. A late guest joins the same cycle. Reconnect during payout grants one miniature. Revoke a visit and restore both players to valid rooms. |
| M2 combat trial | Keelbell for collision, Saffron for shared support and Calico for traps. Six spells each, replayable on the starter board. | Compare each preview with the authoritative replay, including blocked turns, empty servings and wet prints. Replaying identical commands yields identical state. |

**Pass criteria before expanding combat**

- Show each silhouette in a shuffled 200 ms exposure at street scale, then ask ten players familiar with the roster to identify it. Each trade needs at least eight correct answers. Redraw a failed outline before adding particles.
- Run a 200-bot, ten-minute walk covering a dense gathering, a door rush, event completion and a slow receiver. Target p99 room tick under 16 ms. Capture the 100-walker case separately and reconcile actual encoded bytes against the movement table.
- Record p95 frame time for 200 distinct looks at 1280 × 720 on an integrated-GPU laptop and a representative phone. Target 16.7 ms on the laptop and 33.3 ms on the phone. Record device, browser, motion setting and texture residency. Run the compressed WASM gate independently.
- Check that five pairs of first-time guests can recognize each other after a crossing. At least four pairs should choose to do a second shared action without a prompt. Ask what they wanted to show the other person. A silent plaza full of fast avatars fails this test.

**Decision requested.** Approve the two-person doorway prototype, painted layered rigs and the social milestone order. Keep protocol, ownership and rendering changes provisional until accepted through typed ADRs. Leave M3 distributed handoffs, M4 parties and full chat, M5 trade and M6 sharding in their existing milestones.
