# Integrated Dynamics → Horizon (slices 1–35)

A Horizon port of **Integrated Dynamics 1.38.2** (`CyclopsMC/IntegratedDynamics`,
**MIT**), Minecraft 1.21.1 NeoForge, from the exact ATM10 pack jar.

The sections below describe slices 1–8 in detail; slices 9–35 (the Machine
Reader aspects, the energy booleans, the menril resource chain, the wood set,
the crystalized menril and chorus families, the liquid chorus chain, the
string, list and double typed values, the wall torches, the mechanical
chorus variants, the Entity Reader, the Block Reader, the Block Reader's
dimension/biome string aspects, the World Reader's `time`/`totaltime` long
aspects and its `daytime` integer aspect carried by the network into a
Variable Store) are recorded in `notes.md` with their in-game evidence.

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
block-state limit), so it has no part model on the cable yet.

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

What is not here: the logic programmer, materializer, proxy, delay, every other
typed value (NBT, operators), the other part families,
the remaining machines, the menril resource chain beyond the crystallized chunk the
cable recipe needs, screens, energy consumption and the multipart cable
renderer. See `notes.md` for the slice boundary and the gaps.

## The package

One flat `.hmod` (Horizon mod API 0.2), content and code together:

```text
integrateddynamics.hmod
  horizon-mod.toml   the manifest and the only identity (0.2.34)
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
