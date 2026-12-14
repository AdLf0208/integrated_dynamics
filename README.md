# Integrated Dynamics → Horizon (slices 1–8)

A Horizon port of **Integrated Dynamics 1.38.2** (`CyclopsMC/IntegratedDynamics`,
**MIT**), Minecraft 1.21.1 NeoForge, from the exact ATM10 pack jar.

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

What is not here: the logic programmer, materializer, proxy, delay, every other
typed value (string, list, double, NBT, operators), the other part families,
the remaining machines, the menril resource chain beyond the crystallized chunk the
cable recipe needs, screens, energy consumption and the multipart cable
renderer. See `notes.md` for the slice boundary and the gaps.

## The package

One flat `.hmod` (Horizon mod API 0.2), content and code together:

```text
integrateddynamics.hmod
  horizon-mod.toml   the manifest and the only identity (0.2.8)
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

The package pins Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (game 26.3).

```sh
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-id --port ports/integrateddynamics \
    --step test -- env -C ports/integrateddynamics CARGO_INCREMENTAL=0 cargo test
rm -f ports/integrateddynamics/Cargo.lock
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-id --port ports/integrateddynamics \
    --step build -- env -C ports/integrateddynamics CARGO_INCREMENTAL=0 cargo horizon-mod build
cp ports/integrateddynamics/target/horizon-mod/integrateddynamics.hmod ports/integrateddynamics/
cargo horizon-mod check ports/integrateddynamics/integrateddynamics.hmod
cargo horizon-mod fits ports/integrateddynamics/integrateddynamics.hmod --build 0b14f8a
```

The in-game scenario (`tools/e2e.sh`) needs a **launcher-built** game:
`ports/tools/launcher-game.sh build integrateddynamics`, then
`eval "$(ports/tools/launcher-game.sh env integrateddynamics)"` and run the script
inside a build slot. The same Nightly without the package (`CONTROL_GAME`) is the
control leg.

The jar is evidence at
`ports/_shared/carry-work/integrateddynamics/integrateddynamics-1.21.1-neoforge-1.38.2.jar`
(SHA-1 `1a77cf34…c600`, the pack record's hash).

**Local-only** until the maintainer approves publishing (ARCHITECTURE.md §8).
