# Integrated Dynamics → Horizon (slices 1–49)

A Horizon port of **Integrated Dynamics 1.38.2** (`CyclopsMC/IntegratedDynamics`,
**MIT**), Minecraft 1.21.1 NeoForge, from the exact ATM10 pack jar.

The sections below describe slices 1–8 in detail; slices 9–49 (the Machine
Reader aspects, the energy booleans, the menril resource chain, the wood set,
the crystalized menril and chorus families, the liquid chorus chain, the
string, list and double typed values, the wall torches, the mechanical
chorus variants, the Entity Reader, the Block Reader, the Block Reader's
dimension/biome string aspects, the World Reader's `time`/`totaltime` long
aspects and its `daytime` integer aspect carried by the network into a
Variable Store, the Energy Battery's auto-export ticker, its
charge-preserving drop, the Audio Reader's note aspects, the Network
Reader, the Effect Writer, the Inventory Writer's insert/extract/slot
legs, the Machine Writer's energy insert, the Entity Writer's
item-frame rotation, and the Audio Writer's note play) are recorded in
`notes.md` with their in-game evidence.

**Slice 1 is the redstone network:** a **Logic Cable** with a **Redstone Reader**
and a **Redstone Writer** part. The reader samples the redstone level of the
block on its face into the cable network's channel, and every writer on the
connected network emits that level on its own face. It is the mod's
`redstone_transmission` advancement without the variable-card layer.

**Slice 2 is the World Reader:** a **World Reader** part reads the light level of
the block it faces, the weather (clear / rain / thunder) or the day cycle (day /
night) into the same channel, so a writer can switch on the light level, rain or
midnight. It carries the six World aspects whose value fits a redstone level.

**Slice 3 is the Variable Store minimum:** a Variable Store block holding one
exact typed value (integer or boolean), a Variable Card that creates an
`integer:0` in an empty store, and `/integrateddynamics variable` to write the
value; a store touching a cable feeds its redstone level (clamped 0..15) into
the network channel while the stored value itself stays exact.

**Slice 4 adds the `long` typed value:** exact signed 64-bit values (for
example `long:3000000000`) read back exact in the store while the channel
clamps to 15, and values outside the 64-bit range are refused.

**Slice 5 adds the Inventory Reader:** an Inventory Reader part counts the
items in the container on its face (upstream's `count` aspect) — the exact
total reads back in `/integrateddynamics info` (`inventories east=count:N`)
while the cable channel and every writer emit it clamped to 0..15, and an
empty or absent container reads 0.

**Slice 6 adds the Fluid Reader:** a Fluid Reader part reads the amount in
tank 0 of the tank on its face (upstream's `amount` aspect) — the exact
millibuckets read back in `/integrateddynamics info` (`fluids east=amount:N`)
while the cable channel and every writer emit it clamped to 0..15, and an
empty or absent tank reads 0.

**Slice 7 adds the Energy Battery and the Machine Reader:** an Energy Battery
block stores FE in a declared energy buffer (upstream's 1,000,000 FE default,
charged through the pin's energy capability), and a Machine Reader part reads
the stored amount on its face (upstream's `amount` aspect) — the exact FE
reads back in `/integrateddynamics info` (`energies east=amount:N`) while the
cable channel and every writer emit it clamped to 0..15, and an empty battery
reads 0. The Machine Reader is saved in the cable's block entity rather than
a blockstate value (a seventh part value on six faces would exceed the pin's
block-state limit), so it has no part model on the cable yet. A broken battery
keeps its charge on its item (upstream's `copy_energy_battery_data`) and
restores it when placed, clamped to the declared buffer; an empty battery's
item carries nothing.

**Slice 8 adds the Coal Generator:** a Coal Generator block burns coal at
upstream's 20 FE per tick (one load tick per coal, then its 1600-tick smelting
duration) into a declared 32,000 FE buffer — exactly one coal's generation —
that a facing Machine Reader reads like the Energy Battery. Upstream instead
pushes each tick's FE straight to its network or neighbours and stores none;
the accumulation here is this port's recorded minimum shape. Coal goes in by
right-click or `/integrateddynamics fuel`, up to the 64-coal slot; its exact
stored FE reads back in `/integrateddynamics info` like the battery's.

**Slice 31 adds the Entity Reader** (`itemframerotation`): the part is saved in
the cable's block entity like the Machine Reader, and reads the rotation of the
item frame hung on its face into the channel (`entities east=itemframerotation:N`,
0 for no frame), so a writer emits the frame's 0..7 rotation. The Entity
Reader's list/object/itemstack aspects need the typed-value layer and are not
ported.

**Slice 40 adds the Audio Reader**: the part is saved in the cable's block
entity like the Machine and Entity Readers, and every note-block instrument is
an aspect reading the newest note that instrument played near the block on the
reader's face (`audio east=harp:12`, `-1` when it has not played), within
upstream's 64-block range, so a writer emits the note. Upstream's receiver keeps
one tick of events per instrument; the port keeps the newest plays so the value
survives long enough to be read back (recorded in `notes.md`).

**Slice 41 adds the Network Reader**: the part is saved in the cable's block
entity like the other extra readers, and its `cables` aspect reads the size of
the connected cable network it belongs to (`networks east=cables:N`) - this
port's exact answer to upstream's `elementcount` (`network.getElements().size()`,
where a cable is the only network element here). The exact count is the readout
while the redstone channel takes its 0..15 clamp; the other upstream network
aspects (energy, value, variablebyid) need an energy network or the variable
system and are not ported.

**Slice 42 adds the Effect Writer**: the part is saved in the cable's block
entity like the other extra parts, and its `speed` aspect applies the speed
potion effect to the living entity on its face while the network channel is
non-zero (`effects east=speed:<duration>`, `absent` when it has nothing to
apply) - the channel is the duration in redstone levels (200 ticks each). The
info readout is the effect read back from the entity through the pin's living
surface (`living_potion_affected` / `living_effect`), which is upstream's
writer-applies-its-aspect shape carried to the potion-effect family.

**Slice 43 adds the Inventory Writer**: the write half of the inventory family,
saved in the cable's block entity like the other extra parts. It keeps the
container on its face at the cable channel's count of the carried menril chunk
through the pin's `ITEMS` handler (the same one the Inventory Reader reads), so
a chest starts empty at channel 0 and holds exactly three after a touching
Variable Store feeds 3; the info line reads the container back
(`inventories east=inserted:3`). Upstream's writer takes an itemstack from the
network; without the variable system the channel is the count and the item is
fixed, recorded in `notes.md`.

**Slice 44 adds the Inventory Writer's extract direction**: the other half of
the same `ITEMS` handler - the writer pulls the cable channel's count of the
carried menril chunk out of the container on its face once per applied channel
value (a chest holding five reads `east=extracted:0` at channel 0 and three
left after a touching Variable Store feeds 2, `east=extracted:2`), so a settled
channel does not drain a refilled chest. The direction is the writer's aspect:
`insert` (the default) or `extract`.

**Slice 45 adds the Inventory Writer's slot-addressed extract**: the pin's
`ResourceHandler<ItemResource>` has the indexed `extract` beside `extract_any`,
so `/integrateddynamics slot <pos> <face> <any|0..127>` addresses one slot of
the container (the whole handler stays the default) and the extract pulls only
from it - a chest holding 5 in slot 0 and 4 in slot 1 reads `east=extracted:0`,
then a touching Variable Store feeding 2 pulls exactly two out of slot 1
(`east=extracted:2`; slot 1 keeps 2 and slot 0 keeps 5, read through the
independent Inventory Reader). A new selector re-arms the one-shot pull and
clears the last-pull readout.

**Slice 49 adds the Audio Writer**: the write half of the Audio family, saved in
the cable's block entity like the Audio Reader. Its aspect is the note-block
instrument (the same 27 names, `harp` by default); at the cable channel's note
it plays the instrument's sound through the pin's level `play_sound` at upstream's
pitch `2^((note-12)/12)` and records the play in the remembered plays the Audio
Reader reads (`audio_written east=harp:7`). Upstream constructs and posts a
`NoteBlockEvent.Play` - the event its own receiver records - so the port records
into the same memory; a mod cannot post that hook, and the play is not sent to
other mods (recorded in `notes.md`). Only notes 0..24 are written, and the
channel carries 0..15, so notes above 15 are unreachable (the one-channel rule).

What is not here: the logic programmer, materializer, proxy, delay, every other
typed value (NBT, operators), the other part families,
the remaining machines, the menril resource chain beyond the crystallized chunk the
cable recipe needs, screens, energy consumption and the multipart cable
renderer. See `notes.md` for the slice boundary and the gaps.

## The package

One flat `.hmod` (Horizon mod API 0.2), content and code together:

```text
integrateddynamics.hmod
  horizon-mod.toml   the manifest and the only identity (0.2.46)
  Cargo.toml         horizon-mod-api from .horizon/sdk/ (fetched, never shipped)
  src/lib.rs         the one #[mod_api::horizon_mod] impl Hooks + the cable's Parts
  src/runtime.rs     the pure cable and World Reader rules
  src/support.rs     the glue: network recompute, block entity, aspects, commands
  assets/integrateddynamics/   models, textures, lang
  data/integrateddynamics/     block/item definitions, recipe, loot, tag
  LICENSE, LICENSE-NOTICE.md
```

The pre-migration `.hnmod` and its `mixins/` tree are kept, not shipped, under
`ports/_shared/evidence/integrateddynamics/retired-hnmod-0.1.0/`.

## Building and checking

The package pins Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (game 26.3).

The slice pipeline is **GitHub-hosted** (Tier G primary, branch
`test/github-actions-integrateddynamics`):

```sh
bash ports/tools/gh-slice.sh prepare integrateddynamics
bash ports/tools/gh-slice.sh dispatch integrateddynamics
bash ports/tools/gh-slice.sh await integrateddynamics <run-id>
bash ports/tools/gh-slice.sh mirror integrateddynamics <run-id>
```

The workflow is also the package duty: it builds the delivered `.hmod` twice
(byte-identical), runs `cargo horizon-mod check`/`fits` and uploads it as
`hmod-package-<runid>`; `gh-slice.sh mirror` verifies and deploys it to
`integrateddynamics.hmod`. The in-game scenario (`tools/e2e.sh`) runs in the
same hosted workflow, with the inverted `SELFTEST` leg as its counterfactual.
A licensed local fallback needs a **launcher-built** game:
`ports/tools/launcher-game.sh build integrateddynamics`, then
`eval "$(ports/tools/launcher-game.sh env integrateddynamics)"` and run the
script; the same Nightly without the package (`CONTROL_GAME`) is the control
leg.

The jar is evidence at
`ports/_shared/carry-work/integrateddynamics/integrateddynamics-1.21.1-neoforge-1.38.2.jar`
(SHA-1 `1a77cf34…c600`, the pack record's hash).

**Local-only** until the maintainer approves publishing (ARCHITECTURE.md §8).
