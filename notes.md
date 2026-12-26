# Integrated Dynamics → Horizon (slices 1–44)

Port of **Integrated Dynamics 1.38.2** (`CyclopsMC/IntegratedDynamics`, **MIT**
per the jar's `META-INF/neoforge.mods.toml`), Minecraft 1.21.1 NeoForge, from
the exact ATM10 jar: `integrateddynamics-1.21.1-neoforge-1.38.2.jar`,
**4,501,170 B**, SHA-1 `1a77cf34678dcdb3a11ab9695af6ce588e6fc600` (the pack
record's `modrinthHash`), SHA-256
`7dee30453f1e8972962108175cf46c09c7531ab273279888bf2162198d241198`.
Provenance, the jar inventory and the upstream behaviour:
[`FINDINGS.md`](FINDINGS.md). The jar is kept at
`ports/_shared/carry-work/integrateddynamics/`.

**Package version 0.2.43** (slice 46, the Inventory Writer's slot-addressed insert, at the end of this file) - slice 45 was the slot-addressed extract, slice 44 the Inventory Writer's whole-handler extract and insert, slice 43 was the Inventory Writer's insert, slice 42 the Effect Writer's speed aspect, slice 41 the Network Reader's cable-count aspect; slice 40 was the Audio Reader's integer note aspects, slice 39 was the Entity Reader `health` re-gate (blocked: no upstream health aspect), slice 38 the charge-preserving Energy Battery drop, slice 37 was the Energy Battery auto-export ticker, slice 36 the Inventory Reader aspect set proven in game (the recorded AT inversion, no product change) and slice 35 the World Reader's `daytime` integer aspect carried into a Variable Store; slice 34 was the `time`/`totaltime` long aspects; slice 33 was the Block Reader's `dimension`/`biome` string aspects; slice 32 was the Block Reader's integer aspects; slice 31 was the Entity Reader's `itemframerotation` aspect, slice 30 its `health` gate (blocked), slice 29 the double typed value; slice 27 was the wall torches, slice 26 the list typed value, slice 25 the string typed value; slice 24 was the liquid chorus chain; slice 23 was the crystalized chorus variants; slice 22 was the crystalized menril variants; slice 21 (woodset10: the menril wood set beyond
the log - planks/stairs/slab/door/fence/fence gate, stripped and filled
variants, both woods, both floor torches and the berries item; the wall
torches stay `blocked(no-wall-torch-template)`; slice 20's 0.2.20 was the
menril tree minimum: sapling
growth; slice 19's 0.2.19 was the mechanical squeezer and drying
basin; slice 18's 0.2.18 was the Machine Reader role booleans;
slice 17's 0.2.17 was the typed-value transformer
minimum; slice 16's 0.2.16 was the Drying Basin minimum, closing
the menril chain; slice 15's 0.2.15 was the Squeezer minimum; slice 14's
0.2.14 was the menril chain minimum: the
crystalized menril block; slice 13's 0.2.13 was the Inventory Reader remaining
aspects; slice 12's 0.2.12 was the Fluid Reader remaining aspects;
slice 11's 0.2.11 was the Machine Reader `fillratio` aspect;
slice 10's 0.2.10 was the energy booleans
`isfull`/`isempty`/`isnonempty`) at
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.109 (slice 9's 0.2.9
was the `capacity` aspect **recut at
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.109 (the 2026-12-14 campaign pin;
recut + capacity are one slice, stated expressly in slice 9 below). Slice 8's 0.2.8 (the Coal
Generator) was on the retired `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` pin (the 2026-12-09 pin;
slice 6's 0.2.6 added the Fluid Reader, slice 5's 0.2.5 the Inventory Reader, slice 4's 0.2.4 the
`long` typed value, slice 3's 0.2.3 the Variable Store minimum, slice 2's 0.2.2 was built at the
retired `0a875da`, 0.2.0/0.2.1 at `0b14f8a`; slice 7's 0.2.7 added the Energy Battery).
`src/runtime.rs` grew by slices 3–9's rules; a new
slice is the recorded reason to extend it
([slice 3](#slice-3--recut-to-11cd443-the-variable-store-minimum),
[slice 4](#slice-4-the-long-typed-value),
[slice 5](#slice-5-the-inventory-reader-count),
[slice 6](#slice-6-the-fluid-reader-amount),
[slice 7](#slice-7-the-energy-battery-and-the-machine-reader),
[slice 8](#slice-8-the-coal-generator),
[slice 9](#slice-9-the-machine-reader-capacity-aspect-recut-at-7ec3f5b)).

**Class + tier:** `content` / **`deep`** (ledger row; provenance
`ports/_shared/source-map/atm10-sources.csv`). Approach per Horizon's
`docs/modpacks.md`: a deep mod is entities/renderers/dimensions/new hooks; this
slice takes the mod's *network* shape — a cable block entity holding parts —
which is the smallest honest deep behaviour. `precheck-mod.py
integrateddynamics` reports `content · deep · core · P0`, licence `MIT` rank 0.

**Licence:** MIT → **rank 0** (permissive). Local-only until the maintainer
approves publishing (ARCHITECTURE.md §8); the package carries the Cyclops
copyright and the MIT text (`LICENSE`, `LICENSE-NOTICE.md` are inside the
`.hmod`).

**Why now:** licence-first queue; the commit's `deep`/core mechanics row.
More important for the queue: `integrateddynamics` is the **parent of the
`integrated*` family** (`integratedtunnels`, `integratedcrafting`,
`integratedterminals`, `integratedscripting`), so this migration fixes the
shape its children copy — see [the family section](#what-is-family-wide-glue-and-what-is-this-mod-only).
`cyclopscore` (the library) is **mapped, not required**; this slice needs no
library API.

## Slice 1: the redstone network

A Logic Cable, a **Redstone Reader** part and a **Redstone Writer** part. The
reader samples the redstone level of the block on its face into the cable
network's channel; every writer on the connected network emits that level on its
own face. It is upstream's `redstone_transmission` advancement without the
variable-card layer.

### What the slice does

- **`integrateddynamics:cable`** — a non-occluding 4 px core
  (`CableModel.MIN..MAX`, hardness 3.0F), six `part_<face>` enum properties
  (`none|reader|writer`), a `status` property (`inactive|active`), a block
  entity holding the network channel value (`value`, 0..15), and a self-drop
  loot table. Upstream's `waterlogged`/`ticking` states and its multipart
  arms/facades are not carried.
- **Parts** — `integrateddynamics:part_redstone_reader` and
  `..._redstone_writer` **items**, placed on a clicked cable face by the cable's
  `use_item_on` (upstream's `ItemPart.useOn`), consumed outside creative; parts
  live in the cable's state (and its persisted block entity) as upstream's
  multipart data lives in the cable. A face that already holds a part is refused
  (the unported screen).
- **Reader** — `LevelRef::signal(pos, direction)` (the pin's per-face
  `SignalGetter.getSignal`) reads the block on the reader's own face, exactly
  as upstream's `getSignal(targetPos, targetSide)` does; the strongest reading
  on the network is the channel.
- **Writer** — the cable's `block_signal` part answers the channel on the
  writer's face as a **weak** signal (`direct = false`, upstream's aspect
  default), and `is_signal_source` makes the cable a source so wire beside it
  connects.
- **Network** — the connected cable set (6-way adjacency, bounded to 1,024
  cables); the channel is the **maximum** reader reading on the network, and
  every cable in the network stores it. A value change (or a live writer)
  calls `LevelRef::update_neighbors(.., Neighbours)` so the lamp re-reads.
- **Cadence** — a cable's block-entity tick only **queues** it; the network is
  recomputed at `level_tick_post`, where a block entity is back in the world and
  its saved compound can be written. Cables with no reader or writer still
  re-evaluate once per tick in this slice.
- **Harness readout** — `/integrateddynamics info <x> <y> <z>` prints the six
  parts, the channel value and the status; `/integrateddynamics part <x> <y>
  <z> <face> <none|reader|writer>` places/removes a part (the path a click
  cannot reach); `/integrateddynamics probe <x> <y> <z>` prints the strongest
  signal reaching a position.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| ~~Reader reads the target *face*~~ **— withdrawn 2026-11-18** | `LevelRef::signal(pos, direction)` **is** the target-face read | the SDK has the per-face read the `.hnmod` pin lacked; the 0.1.0 deviation ("strongest of the six neighbours") is gone and the reader is upstream-faithful |
| A writer writes the active aspect's variable-card value | the writer writes the network channel: **max** reader level on the connected cables | one integer channel per network stands in for the variable system; the card slot and aspect selection are out of slice |
| Parts require a variable card and an aspect, and a writer is active only with one | always on once placed; `status=active` when the channel is > 0 | no card/inventory UI in this slice |
| Cable network id is maintained incrementally on add/remove | connected set recomputed each level tick | safe and simple at a handful of cables; a per-network dirty cache is future work |
| Cable draws multipart core + arms + part models from its block entity | content multipart: 4 px core + the carried part models per face/status | content blocks cannot draw a block-entity model |
| Parts can sit on a *fake cable* in an otherwise empty block | not carried: a part is only placed on a real cable | the fake-cable network is a separate feature |
| Cable and parts drop themselves (code path) | self-drop loot tables, 26.3 singular `condition` | the jar has no loot tables for them |
| Cable recipe: 3 per craft | carried with a `crystalized_menril_chunk` item from the jar; part recipes **not** carried | the part recipes need `variable_transformer_input/output`, which belong to the variable system |
| A writer emits strong power when its aspect says so | weak only (`direct = false`) | the aspect layer is out of slice; a `direct` face answers 0 as upstream's default does |

### Library APIs the slice shrank around (`cyclopscore`, mapped)

`cyclopscore` is a Horizon *mapped* library (not ported). This slice needed none
of it; what it would have provided and how the slice avoids it:

| `cyclopscore` API | What it gave upstream | Here |
|---|---|---|
| `PartHelpers.addPart` / `IPartContainer` | the cable's six-slot part container | the cable's six `part_<face>` state properties + block entity |
| `PartTarget` / `PartPos` | centre + target pos/side pairs | the face property and `face_normal` in the pure runtime |
| `EnumFacingMap`, `DimPos` | face- and dimension-keyed maps | plain arrays and `[i32; 3]` positions |
| `INetwork` / `NetworkHelpers` | the incremental network graph | `collect_network` over the connected cable set |
| `DynamicRedstone` capability | writer output through a block capability | `block_signal` + `is_signal_source` on the cable Part |
| `Helpers`, `BlockEntityHelpers` | misc world/level helpers | the SDK's `LevelRef`/`Host` helpers |
| `IValuedCyclicItemWrapper` (config) | the config file | none: the slice has no config, upstream defaults are baked |

### Gaps (next slices)

1. the **variable system**: slices 3–4 carry its minimum (a Variable Store holding
   one exact integer, boolean or long value, a Variable Card that creates it);
   logic programmer, materializer, proxy, delay, variable transformers and every
   other typed value (string, list, double, NBT, operators) stand as
   `blocked(typed-value: <part>)`, with string/list under
   `blocked(typed-value: value-types)`;
2. the remaining parts (entity/machine/audio/
   network/effect/panel/connector, the inventory writer) and the
   **facade**/fake-cable placement — the World Reader shipped in slice 2, the
   Inventory Reader's count aspect in slice 5, the Fluid Reader's amount in
   slice 6 and the Machine Reader's energy amount (slice 7, saved-flag
   encoding) stand shipped; the other reader/writer families and machine
   aspects stand;
3. the **screens** (part settings, writer aspect card slot, display panel);
4. **energy consumption** of parts and the network's power (upstream's
   `getConsumptionRate`);
5. the **menril resource chain** (log/wood/chunk smelting/squeezer/basin) beyond
   the crystallized chunk the cable recipe needs;
6. the **machines** (energy battery auto-export/variable capacity,
   squeezer/drying basin) — the Energy Battery's buffer minimum shipped in
   slice 7 and the Coal Generator in slice 8;
7. the multipart cable **renderer** (arms, facades, lit tint, part animations);
8. per-face channels (upstream one variable per reader) — this slice is one
   channel per network, the maximum reading.

## Slice 2: the World Reader

**Chosen from** the gap list's item 2 ("every other part … and the facade/fake-cable
placement"): the **World Reader** (`upstream PartTypeWorldReader` +
`Aspects.Read.World`) is the reader family whose aspects fit the network's integer
redstone channel exactly, so it adds a real family without pulling in the typed
value layer. It is a `deep`-shaped job in the port's own sense — the cable's block
entity holds a part that reads world state the server alone knows — not a
`machines`/`data` job.

### What the slice does

- **`integrateddynamics:part_world_reader`** item and part value
  (`part_<face>=world_reader` on the cable, six multipart models carried from the
  jar with `part/world_reader_back.png` / `front.png`).
- **Aspect** per World Reader face, saved in the cable's block entity as
  `aspect_<face>` (the part screen that selects one is gap 3, so a placed part
  starts at `light`; `/integrateddynamics aspect <pos> <face> <aspect>` selects
  another, operator-only like the `part` command).
- **The six aspects whose value fits the channel** (upstream's 14 trimmed to the
  ones a redstone level can carry):

  | aspect | reading | upstream |
  |---|---|---|
  | `light` | `getMaxLocalRawBrightness(target)` = max(block light, sky light − sky darkening) | `read.integer.world.lightlevel` |
  | `weather_clear` | 15 when not raining | `read.boolean.world.weather.clear` |
  | `weather_raining` | 15 when raining | `read.boolean.world.weather.raining` |
  | `weather_thunder` | 15 when thundering | `read.boolean.world.weather.thunder` |
  | `isday` | 15 when `!hasFixedTime && skyDarken < 4` (vanilla `Level.isDay`) | `read.boolean.world.isday` |
  | `isnight` | 15 when the inverse | `read.boolean.world.isnight` |

- **Same channel rule as slice 1**: every reader on the connected network
  contributes a reading, the channel is the strongest, and every Redstone Writer
  on that network emits it from its own face.
- **Readout**: `/integrateddynamics info` gained an `aspects up=light,…` line,
  and `/integrateddynamics aspect` reports `World Reader at x,y,z (face): aspect
  name`; an unknown aspect and a face without a World Reader are refused with
  their own replies.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The aspect is picked in the part screen with a variable card | saved `aspect_<face>` name set by the operator command; a placed part defaults to `light` | the part screen is gap 3; a default keeps the item usable without it |
| The reader's value is the bound aspect's typed value | the six aspects that are a boolean or 0..15 integer, mapped to a redstone level (boolean → 15/0, upstream's own boolean-to-redstone rule) | one integer channel per network (slice 1); the other eight World aspects need the typed value layer (gap 1) |
| `isRaining`/`isThundering` are level properties | `LevelRef::is_raining` / `is_thundering` | the pin's per-level reads |
| `getMaxLocalRawBrightness` includes a per-position sky darkening | `brightness(Block)` vs `brightness(Sky) − get_sky_darken()` | the same vanilla formula; the pin has no single combined read on `LevelRef` |
| World Reader aspects are active only with a card | active while the channel is > 0, like slice 1's parts | no card layer in this slice |

### Coverage (ruling 2026-11-20)

| family in the jar | state | where |
|---|---|---|
| `part_world_reader` item + part placement | **tested** | e2e phase O (right-click places it, `info` reports `west=world_reader`); the control leg refuses the id |
| aspect `light` | **tested** | e2e H (glowstone 15) / I (stone 0) — the differential |
| aspect `weather_raining` | **tested** | e2e J (clear 0, rain 15) |
| aspect `weather_clear` | **tested** | e2e K (clear 15, rain 0) |
| aspect `weather_thunder` | **tested** | e2e L (thunder 15, clear 0) |
| aspect `isday` | **tested** | e2e M (noon 15, midnight 0) |
| aspect `isnight` | **tested** | e2e N (midnight 15, noon 0) |
| `/integrateddynamics aspect` | **tested** | every aspect call's reply; phase P refuses an unknown aspect and a face with no World Reader |
| `/integrateddynamics info` aspects line | **tested** | e2e H/O (`expect_aspect`, parsed reply) |
| the other eight World aspects (`raincountdown`, `ticktime`, `daytime`, `tps`, `time`, `totaltime`, `name`, `players`) | **not ported** | they need the variable system's typed values (gap 1) |
| the World Reader part recipe | **not carried** | like the redstone parts, it needs `variable_transformer_input/output` (gap 1); nothing to craft |
| the part screen (aspect selection) | **not ported** | gap 3; the operator command stands in |

### Red → green (slice 2, TDD)

1. **Red** `runtime::tests::a_world_reader_is_a_known_part` — the state table did
   not accept the value:
   `panicked at src/runtime.rs:236:9: the cable's state must accept a world reader`
   (`test result: FAILED. 20 passed; 1 failed`). **Green**: `Part::WorldReader` +
   `from_name`/`name`.
2. **Red** `runtime::tests::a_world_reader_keeps_its_cable_active` —
   `assertion left == right failed … left: Inactive right: Active`
   (`test result: FAILED. 21 passed; 1 failed`). **Green**: `PartSlots::has_part`
   is what `status_for` asks.
3. **Red** the aspect API did not exist: `error[E0433]: cannot find type
   `WorldAspect` in this scope`, `error[E0425]: cannot find function
   `world_reading``, `error[E0422]: cannot find struct … `WorldView``.
   **Green**: `WorldAspect`, `WorldView`, `world_reading` + their tests.
4. **Green** 24 tests (20 carried + 4 new), clippy clean, fmt clean, two
   `cmp`-identical builds.

**`Parts` → `PartSlots`.** `cargo horizon-mod fits --build 0b14f8a` on the 0.2.1
package reported `does not fit: 1 item changed — the type Parts can no longer be
built with a literal, and src/runtime.rs:96 builds it`. That is the fits
heuristic resolving the port's `Parts` against the SDK's own non-constructible
`Parts` (same hash in every cached build), i.e. a false positive; the rename
removes it, and 0.2.2 reports `0b14f8a fits`.

## Slice 3 + recut to `11cd443`: the Variable Store minimum

**Chosen from** the gap list's item 1 (the variable system / typed value layer),
gate-first at the new pin. Census first (logged in
`ports/_shared/evidence/integrateddynamics/repin-11cd443/gate-census.log`):
`0a875da` → `11cd443` is strictly additive (hooks 749→819, handles 1795→1930,
types 1656→1834, traits 219→231, functions 63→68, 0 removals; `package_format` 6,
`content_api` "0.2", mixins rev+patch and toolchain 1.99.1 unchanged in both
`sdk.json` files), and the jar licence re-cites MIT rank 0 (`dispatch-gate.py`
exit 0: ours on main, publish an Update). The typed-value side of the gate is
shut in the SDK itself: grepping the 11cd443 crates for a variable-store,
variable-card, materializer, proxy, delay or typed-value system finds only
unrelated "typed value" doc hits (game-rule values, data maps) — so the subset
below is port-owned logic on surfaces this port already proves (a declared
block entity, a block-scoped `use_item_on`, typed commands, the cable tick),
and every part that needs a screen, a menu or a value type this slice does not
carry is recorded `blocked(typed-value: <part>)` instead of being faked.

### What the slice does

- **`integrateddynamics:variablestore`** — the jar's Variable Store block
  (its orientable block model and top/front/side textures carried), with a
  block entity holding one typed value: `var_kind` (`integer`/`boolean`) plus
  the exact payload (`var_int` long, `var_bool` byte). A self-drop loot table
  in the 26.3 singular-`condition` shape.
- **`integrateddynamics:variable`** — the jar's Variable Card item (texture
  carried; model adapted from the jar's CyclopsCore flat parent to vanilla
  `item/generated`). Clicking it onto an empty Variable Store creates an
  `integer:0` value and consumes the card outside creative; a store that
  already holds a value refuses the click and keeps its value.
- **Typed values** (`runtime::TypedValue`) — `integer` (exact `i64`) and
  `boolean`, parsed from text, reported exact (`integer:42`, `boolean:true`)
  and read by a cable network as a redstone level (integer clamped 0..15,
  boolean 15/0 — upstream's own conversion). `/integrateddynamics variable
  <pos> <type> <value>` (operator-only, like `aspect`) writes a value to a
  store; `/integrateddynamics info <pos>` on a store reports the exact value.
  An uncarried type (`string`, `list`, …) and a non-store position are refused
  by name; a malformed value for a carried type is refused too.
- **Through the cable network** — the cable recompute now also reads every
  Variable Store touching a cable in the network: its typed value's redstone
  level joins the same strongest-reading channel the readers feed, so a
  Redstone Writer anywhere on that network emits it. The stored value stays
  exact in the store independent of the clamp (42 in the store, 15 on the wire).

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| Cards are written by the Logic Programmer and hold one of ~20 value types, incl. operators and lists | the card creates `integer:0`; `/integrateddynamics variable` sets an integer or boolean | the logic programmer and its screen are `blocked(typed-value: logic-programmer)`; the operator command is slice 2's `aspect` precedent |
| The store holds many cards in slots, chosen per part aspect | one typed value per store | the multi-slot inventory/menu is `blocked(typed-value: variable-store-slots)`; one value is the gated minimum |
| A part bound to a stored variable reads it through the network's variable system | a touching store feeds the network's redstone channel (strongest-reading max, as slices 1–2) | the channel is this port's one-integer network value; per-part channels are gap 8 |
| Materializer / proxy / delay blocks materialise, proxy and delay values on the network | not carried: `blocked(typed-value: materializer)`, `blocked(typed-value: proxy)`, `blocked(typed-value: delay)` | no SDK surface for them (gate census); each needs its own block-entity behaviour slice |
| Variable transformers (`variable_transformer_input/output`) convert card values | not carried: `blocked(typed-value: variable-transformer)` | they belong to the logic-programmer value layer |
| Store block states include `facing` | no facing state; the jar's orientable model on the default variant | a content block's custom enum states need model variants per value; orientation is cosmetic here and recorded |

### Coverage (slice 3)

| family in the jar | state | where |
|---|---|---|
| `variablestore` block + block entity | **tested** | e2e Q (setblock place, click, info exact read-back) |
| `variable` card item click on a store | **tested** | e2e Q (`integer:0` created) |
| typed integer exact + through cable network | **tested** | e2e Q (7: store exact, cable value 7, probe 7, lamp lit) |
| typed integer beyond redstone range | **tested** | e2e R (42 exact in store, channel/probe clamped 15) |
| typed boolean true/false exact | **tested** | e2e R (`boolean:true`→15 lit, `boolean:false`→0 dark) |
| typed negative integer | **tested** | e2e R (-5 exact in store, channel 0) |
| `/integrateddynamics variable` refusals | **tested** | e2e S (type `string`, non-store position) |
| `/integrateddynamics info` on a store | **tested** | e2e Q/R parsed exact every write |
| cable network + World Reader six aspects (slices 1–2) | **tested same run** | e2e A–P on the recut bytes |
| other value types (string/list/double/NBT/operators/stacks) | **blocked(typed-value: value-types)** | refused by name in e2e S; storage is the integer/boolean/long tags only (`long` itself is slice 4, tested in e2e T) |
| logic programmer, materializer, proxy, delay, variable transformers, store slots/menu | **blocked(typed-value: logic-programmer / materializer / proxy / delay / variable-transformer / variable-store-slots)** | no SDK surface (gate census); screens are gap 3 |
| `variablestore` / `variable` recipes | **not carried** | the store recipe needs the uncarried crystallised menril block; cards are given/clicked in the harness, as the part items are |

### Red → green (slice 3, TDD)

1. **Red** `runtime::tests::a_typed_integer_keeps_its_exact_value` (and its
   three siblings) on the recut 0.2.3 manifest: `error[E0433]: cannot find
   type TypedValue in this scope` ×14, exit 101 (`sdk-test-red.log`, scoped
   local after the forwarded test step failed with exit 125 on the remote
   `env -C` form). **Green**: `TypedValue` + parse/exact/redstone rules, 28
   tests pass forwarded.

## Slice 4: the long typed value

**Chosen from** gap 1's remainder (`blocked(typed-value: value-types)` for the
World Reader's uncarried long aspects), gate-first at pin `11cd443` (logged in
`ports/_shared/evidence/integrateddynamics-longvalue/gate.log`). Upstream at tag
`1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, the pack jar's
`ValueTypeLong.class` present): the type is named `long`
(`ValueTypeLong.java:26`), its default is `0L` (:31), it serializes to a
`LongTag` and deserializes only `TAG_LONG` (:40-51), and `parseString` is
`Long.parseLong` with refusal on `NumberFormatException` (:59-66) — a signed
64-bit exact value (`private final long value`, :169). Its sibling `integer` is
a Java `int` (`Integer.parseInt`, `IntTag`), so `long` is a distinct type, not
an alias. The World Reader's `time`/`totaltime` aspects are its long readers
(`Aspects.java:802-809`, `Level::getDayTime`/`getGameTime`). Upstream has no
long-to-redstone writer aspect (the redstone write builders cover boolean and
integer only, `AspectWriteBuilders.java:262-265`), so the channel clamp below is
this port's slice-3 extension applied to long, as the slice brief requires.
The `11cd443` SDK has no typed-value or variable-store surface (grep over its
crates finds only unrelated "typed value" doc hits) — absent, and not needed:
the store's block entity already proves `Tag::Long` storage for the integer
payload. The extension points are port-owned: `runtime::TypedValue`
(parse/type_name/exact_string/redstone_level), `support::typed_at` /
`set_typed_value` (`var_kind` + `var_long`), and the `variable` command's type
gate. String and list stay `blocked(typed-value: value-types)` and were not
attempted.

### What the slice does

- **`TypedValue::Long(i64)`** — a distinct variant beside `Integer`/`Boolean`:
  `parse("long", …)` is exact signed 64-bit (`3000000000`, `i64::MIN`/`MAX`
  round-trip; overflow and non-numeric text parse to `None`, as upstream's
  `Long.parseLong` refuses), `type_name` is `long`, and the exact readout is
  `long:<digits>` (a long 42 is not an integer 42).
- **Store** — `var_kind=long` with the payload in `var_long` as a `Tag::Long`;
  `/integrateddynamics variable <pos> long <value>` (operator-only) writes it
  and `/integrateddynamics info <pos>` reads it back exact. An overflowing
  value is refused by name and the stored value is unchanged.
- **Through the cable network** — a touching store's long feeds the channel as
  its redstone level, clamped 0..15 like the integer (3000000000 stays exact in
  the store and reads 15 on the cable and the probe; a negative long reads
  exact with channel 0).

### Coverage (slice 4)

| family in the jar | state | where |
|---|---|---|
| typed long exact beyond i32 (`long:3000000000`) | **tested** | e2e T (parsed digits exact on the store read-back, cable value 15, probe 15, lamp lit) |
| typed long at the range edge (`long:9223372036854775807`) | **tested** | e2e T (exact in store, channel 15) |
| typed negative long (`long:-3000000000`) | **tested** | e2e T (exact in store, channel/probe 0, lamp dark) |
| typed long overflow refusal (9223372036854775808) | **tested** | e2e T (`invalid long variable value`, stored long unchanged) |
| typed integer/boolean + refusals (slice 3) | **tested same run** | e2e Q/R/S on the 0.2.4 bytes |
| cable network + World Reader six aspects (slices 1–2) | **tested same run** | e2e A–G and H–P on the 0.2.4 bytes |
| other value types (string/list/double/NBT/operators/stacks) | **blocked(typed-value: value-types)** | refused by name in e2e S; unchanged by this slice |
| World `time`/`totaltime` long aspects | **not ported** | they are long reads of day/game time; the one-integer channel cannot carry them exact (gap 1/8) |

### Red → green (slice 4, TDD)

1. **Red** `runtime::tests::a_typed_long_keeps_its_exact_value_beyond_i32` (and
   `a_typed_long_reads_as_its_redstone_level`): `error[E0599]: no variant or
   associated item named Long found for enum TypedValue` ×9, exit 101,
   forwarded (`sdk-test-red-forwarded.log` in
   `ports/_shared/evidence/integrateddynamics-longvalue/`). **Green**:
   `TypedValue::Long` + parse/exact/redstone rules, 30 tests pass forwarded.

## Slice 5: the Inventory Reader (count aspect)

**Chosen from** gap 2's remaining reader/writer families, gate-first at pin
`11cd443` (logged in
`ports/_shared/evidence/integrateddynamics-inventoryreader/gate.log`). Upstream
at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`):
`PartTypeInventoryReader.java:19-30` registers ten aspects; the integer ones
in `Aspects.Read.Inventory` are `count` (`Aspects.java:439-451`, the summed
stack counts), `slots` (:452-455) and `slotsfilled` (:456-468); the booleans
`full`/`empty`/`nonempty`/`applicable` (:398-437) would also fit the channel
as 15/0; `fillratio` (double, :470-482), `itemstacks` (list, :484-486) and the
item-stack slot (object, :488-489) need typed values and stay
`blocked(typed-value: value-types)`. The read source is the target block's
`Capabilities.ItemHandler.BLOCK` on the part's side
(`AspectReadBuilders.java:274-277`); the pin answers the same slots through
its `ITEMS` capability handler (`level.capability(host, &ITEMS, target, side)`,
the route `ports/actuallyadditions` uses for a neighbour inventory — the
underlying `container_size`/`container_stack` are hidden backend methods, not
reachable on `&dyn Host`). The clamp is the channel's standing rule: upstream
passes the raw integer to the redstone writer (`AspectWriteBuilders.java:70`,
:264-265) and vanilla signal reads clamp 0..15; the exact count stays the
readout. String and list stay `blocked(typed-value: value-types)` and were not
attempted.

### What the slice does

- **`integrateddynamics:part_inventory_reader`** item and part value
  (`part_<face>=inventory_reader` on the cable, six multipart models carried
  from the jar with `part/inventory_reader_back.png` / `front.png`).
- **Aspect `count`** per Inventory Reader face, saved in the cable's block
  entity as `aspect_<face>` (the part screen is still gap 3, so a placed part
  starts at `count`; `/integrateddynamics aspect <pos> <face> count` selects
  it, operator-only like the World Reader's, and any other name is refused by
  name). The reading is upstream's sum of every slot's stack count; an empty
  slot or a target with no container contributes 0.
- **Same channel rule as slices 1–2**: every reader on the connected network
  contributes a reading and the channel is the strongest, clamped 0..15; every
  Redstone Writer emits it. The exact count is reported unclamped by
  `/integrateddynamics info` as an `inventories east=count:N` line (and the
  aspect joins the `aspects` line), so a chest of 25 reads exact 25 at the
  cable while the channel and a writer's probe read 15.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The aspect is picked in the part screen with a variable card | saved `aspect_<face>` name set by the operator command; a placed part defaults to `count` | the part screen is gap 3; a default keeps the item usable without it |
| The reader's value is the bound aspect's typed value on the network's variable system | the count aspect's exact total is the `info` readout, and its 0..15 clamp joins the one strongest-reading channel | one integer channel per network (slice 1); per-part typed channels are gap 8 |
| Ten aspects (booleans, three integers, double, list, object) | `count` only | the brief's minimum; `slots`/`slotsfilled` and the booleans fit the channel but are not ported this slice, and the typed aspects stand blocked |
| Inventory Reader aspects are active only with a card | active while the channel is > 0, like slices 1–2's parts | no card layer in this slice |

### Coverage (slice 5)

| family in the jar | state | where |
|---|---|---|
| `part_inventory_reader` item + part placement | **tested** | e2e U2 (right-click places it, `info` reports `west=inventory_reader`); the control leg refuses the id |
| aspect `count`, exact below the clamp | **tested** | e2e U (7 stone in a chest: `inventories east=count:7`, cable value 7, probe 7, lamp lit) |
| aspect `count`, exact above the clamp | **tested** | e2e U (20 stone + 5 dirt: exact `count:25`, cable value 15, probe 15, lamp lit) |
| empty/absent container differential | **tested** | e2e U (empty chest and a cleared chest: exact `count:0`, channel 0, lamp dark) |
| `/integrateddynamics aspect` on an inventory face | **tested** | e2e U (`aspect count` accepted and reported; `slots` refused by name) |
| `/integrateddynamics info` aspects + inventories lines | **tested** | e2e U (`aspects east=count`, parsed exact counts) |
| aspects `slots`, `slotsfilled`, `full`, `empty`, `nonempty`, `applicable` | **not ported** | they fit the channel (integers exact, booleans 15/0) but this slice carries the count minimum; `slots` is refused by name in e2e U |
| aspect `fillratio` (double), `itemstacks` (list), item-stack slot | **blocked(typed-value: value-types)** | unchanged; string/list stand |
| the Inventory Reader part recipe | **not carried** | it needs `variable_transformer_input` (gap 1), like the other part recipes |

### Red → green (slice 5, TDD)

1. **Red** `runtime::tests::an_inventory_reader_is_a_known_part` (and its three
   siblings) on the 0.2.5 manifest: `error[E0599]: no variant … InventoryReader`
   ×3, `error[E0433]: cannot find type InventoryAspect` ×14,
   `error[E0425]: cannot find function inventory_reading` (28 errors, exit 101,
   forwarded — `sdk-test-red-forwarded.log`). **Green**: `Part::InventoryReader`,
   `InventoryAspect::Count`, `inventory_count` / `inventory_reading` /
   `inventory_redstone_level`, 34 tests pass forwarded. One glue correction on
   the way: the container read first named the hidden backend methods
   (`E0599` on `&dyn Host`), then the capability route hit `E0502` on the held
   immutable borrow in the recompute — fixed with per-call `&*host` reborrows;
   both are recorded in the gate log's correction note.

## Slice 6: the Fluid Reader (amount aspect)

**Chosen from** gap 2's remaining reader/writer families, gate-first at pin
`11cd443` (logged in
`ports/_shared/evidence/integrateddynamics-fluidreader/gate.log`). Upstream
at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`):
`PartTypeFluidReader.java:19-34` registers fourteen aspects; the integer ones
in `Aspects.Read.Fluid` are `amount` (`Aspects.java:320-323`, the activatable
tank's amount at the default tank id 0), `totalamount` (:324-339), `capacity`,
`totalcapacity` and `tanks`; the booleans `full`/`empty`/`nonempty`/
`applicable` (:284-318) would also fit the channel as 15/0; `fillratio`
(double), the two lists and the fluid-stack/block objects need typed values
and stay `blocked(typed-value: value-types)`. The read source is the target
block's `Capabilities.FluidHandler.BLOCK` on the part's side
(`AspectReadBuilders.java:222-226`). **Energy was deferred**: upstream has no
energy reader part — energy amounts are Machine Reader aspects
(`INTEGER_ENERGYSTORED`, `Aspects.java:639-642`, property `amount`), and the
pin's `ENERGY` capability answers only a mod block entity's declared buffer,
of which this package has none yet (the energy battery is gap 6). Fluid has a
vanilla target the pin answers today: the `FLUIDS` capability
(`level.capability(host, &FLUIDS, target, Some(side))`, handler `size`/
`amount` per tank — the ITEMS route slice 5 proved) reads a water cauldron's
one tank in exact thirds of a bucket (333/666/1000 mB). String and list stay
`blocked(typed-value: value-types)` and were not attempted.

### What the slice does

- **`integrateddynamics:part_fluid_reader`** item and part value
  (`part_<face>=fluid_reader` on the cable, six multipart models carried
  from the jar with `part/fluid_reader_back.png` / `front.png`).
- **Aspect `amount`** per Fluid Reader face, saved in the cable's block
  entity as `aspect_<face>` (the part screen is still gap 3, so a placed part
  starts at `amount`; `/integrateddynamics aspect <pos> <face> amount`
  selects it, operator-only like the other readers', and any other name is
  refused by name). The reading is upstream's tank-0 amount; an empty slot or
  a target with no tank contributes 0.
- **Same channel rule as slices 1–5**: every reader on the connected network
  contributes a reading and the channel is the strongest, clamped 0..15; every
  Redstone Writer emits it. The exact amount is reported unclamped by
  `/integrateddynamics info` as a `fluids east=amount:N` line (and the aspect
  joins the `aspects` line), so a full water cauldron reads exact 1000 at the
  cable while the channel and a writer's probe read 15.
- **The cable's `status` blockstate is dropped** (see deviations): the sixth
  part value took the cable to 6^6 x 2 = 93,312 states, over the pin's
  65,536-state block limit, and the first 0.2.6 e2e crashed at load with
  `TooManyStates`. Without `status` the cable is 46,656 states; the writer
  keeps its inactive model, and part status stays exact in the BE-derived
  `info` readout but no longer selects a model.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The aspect is picked in the part screen with a variable card | saved `aspect_<face>` name set by the operator command; a placed part defaults to `amount` | the part screen is gap 3; a default keeps the item usable without it |
| The reader's value is the bound aspect's typed value on the network's variable system | the amount aspect's exact millibuckets are the `info` readout, and its 0..15 clamp joins the one strongest-reading channel | one integer channel per network (slice 1); per-part typed channels are gap 8 |
| Fourteen aspects (booleans, five integers, double, lists, objects) | `amount` only | the brief's minimum; `totalamount` and the rest are refused by name, and the typed aspects stand blocked |
| Cable `status` state selects the writer's active/inactive model | no `status` state; the writer model is always the inactive one | 93,312 states exceeds the pin's 65,536-state block limit (measured `TooManyStates` crash); status remains in the `info` readout |
| Fluid Reader aspects are active only with a card | active while the channel is > 0, like slices 1–5's parts | no card layer in this slice |

### Coverage (slice 6)

| family in the jar | state | where |
|---|---|---|
| `part_fluid_reader` item + part placement | **tested** | e2e V2 (right-click places it, `info` reports `west=fluid_reader`); the control leg refuses the id |
| aspect `amount`, exact above the clamp | **tested** | e2e V (water cauldron level 1: `fluids east=amount:333`, cable value 15, probe 15, lamp lit; level 3: exact `amount:1000`, channel/probe 15) |
| empty/absent tank differential | **tested** | e2e V (empty cauldron: exact `amount:0`, channel/probe 0, lamp dark; emptied cauldron back to 0) |
| `/integrateddynamics aspect` on a fluid face | **tested** | e2e V (`aspect amount` accepted and reported; `totalamount` refused by name) |
| `/integrateddynamics info` aspects + fluids lines | **tested** | e2e V (`aspects east=amount`, parsed exact amounts) |
| aspects `totalamount`, `capacity`, `totalcapacity`, `tanks`, `full`, `empty`, `nonempty`, `applicable` | **not ported** | they fit the channel (integers exact, booleans 15/0) but this slice carries the amount minimum; `totalamount` is refused by name in e2e V |
| aspect `fillratio` (double), tank lists, fluid-stack/block slots | **blocked(typed-value: value-types)** | unchanged; string/list stand |
| energy reader aspects (`amount`/`capacity` energy stored) | **not ported** | upstream reads them through the Machine Reader part, and no energy store exists in this package to face; the pin's `ENERGY` capability is proven present but targetless here |
| the Fluid Reader part recipe | **not carried** | it needs `variable_transformer_input` (gap 1), like the other part recipes |

### Red → green (slice 6, TDD)

1. **Red** `runtime::tests::a_fluid_reader_is_a_known_part` (and its three
   siblings) on the 0.2.6 manifest: `error[E0599]: no variant … FluidReader`
   ×3, `error[E0433]: cannot find type FluidAspect` ×14,
   `error[E0425]: cannot find function fluid_reading` (28 errors, exit 101,
   forwarded — `sdk-test-red-forwarded.log`; the first forwarded attempt used
   the `env -C` form and failed exit 125 on the remote, the slice-3 test
   precedent, then the port-cwd form ran). **Green**: `Part::FluidReader`,
   `FluidAspect::Amount`, `fluid_reading` / `fluid_redstone_level`, 38 tests
   pass forwarded.
2. **Load correction**: the first 0.2.6 launcher e2e crashed at load,
   `block integrateddynamics:cable: TooManyStates` (93,312 > 65,536 states);
   dropping the cosmetic `status` state (above) fixed the load, after which
   the full ladder and all three e2e legs re-ran green on the final bytes.

## Slice 7: the Energy Battery and the Machine Reader

**Chosen from** gap 6 (the machines) and slice 6's deferred energy reader,
gate-first at pin `11cd443` (logged in
`ports/_shared/evidence/integrateddynamics-energybattery/gate.log`). Upstream
at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`):
there is no energy reader part — energy amounts are Machine Reader aspects
(`Aspects.Read.Machine`, `PartTypeMachineReader.java:19-47`): `amount`
(`Aspects.java:639-642`, `getEnergyStored()` or 0) and `capacity` (:643-647)
over `Capabilities.EnergyStorage.BLOCK` on the part's side
(`EnergyHelpers.java:37-38`, `Aspects.java:597`), plus a `fillratio` double
and eight booleans. The Energy Battery (`BlockEntityEnergyBattery.java:33-35`)
persists an int `energy` and an int `capacity` (default
`BlockEnergyBatteryConfig.java:37` = 1,000,000 FE), receives up to the room
left with no per-call limit (:132-142), extracts per call capped at
`max(capacity/2000, 2000)` (:123-129, :145-155), can receive and extract on
every side (:93-100), and drains to neighbours only under a redstone signal
(:171-181, not carried). The pin declares the same shape:
`Registrar::block_energy` with a `ModEnergyBuffer` (capacity, per-call
insert/extract limits, per-face insert/extract) whose amount lives in the
block entity's saved compound as the int `energy`
(`horizon-mod-vocab` `containers.rs:236-251`, `default_capabilities.rs:40`);
the `ENERGY` capability (`energy_capability.rs:27-35`) answers it per side —
the FLUIDS route slices 5–6 proved. String and list stay
`blocked(typed-value: value-types)` and were not attempted.

### What the slice does

- **`integrateddynamics:energy_battery`** — the jar's Energy Battery block
  (its orientable block model, the full item model and its three textures
  carried), with a block entity holding the saved `energy` int and a declared
  `block_energy` buffer: capacity 1,000,000 (upstream's default), max insert
  1,000,000 (upstream's receive is bounded only by the room), max extract
  2,000 (upstream's `getEnergyPerTick` at that capacity), every face both
  ways. A self-drop loot table in the 26.3 singular-`condition` shape (the
  charge is not copied onto the drop; see deviations). `/integrateddynamics
  battery <pos> <amount>` (operator-only) charges it by inserting through the
  `ENERGY` capability in a transaction — the declared capacity and per-call
  limit clamp exactly as a neighbour's insert would — and `/integrateddynamics
  info <pos>` on a battery reports the exact stored FE.
- **`integrateddynamics:part_machine_reader`** item and part value
  (`Part::MachineReader`), placed on a cable face by right-click or the
  operator `part` command like the other readers (the part screen is still
  gap 3). **The part is saved in the cable's block entity** (`machine_<face>`
  byte), not a `part_<face>` state value: a seventh enum value on six faces
  is 7^6 = 117,649 states, over the pin's 65,536-state block limit (the
  slice-6 `TooManyStates` crash, recounted before this slice's e2e in the
  gate log). The effective parts the recompute and `info` read overlay the
  saved flags on faces the state leaves `none`; a state part on the face
  wins. Its jar block/item models and two textures are carried (the item
  model renders), but no multipart model shows on the cable.
- **Aspect `amount`** per Machine Reader face, saved as `aspect_<face>` (a
  placed part defaults to `amount`; `/integrateddynamics aspect <pos> <face>
  amount` selects it, operator-only, and any other name — `capacity` is the
  e2e's refusal — is refused by name). The reading is upstream's stored
  energy through the `ENERGY` capability on the target's side toward the
  cable; no storage there reads 0.
- **Same channel rule as slices 1–6**: every reader on the connected network
  contributes a reading and the channel is the strongest, clamped 0..15;
  every Redstone Writer emits it. The exact FE is reported unclamped by
  `/integrateddynamics info` as an `energies east=amount:N` line (and the
  aspect joins the `aspects` line), so a battery charged to 500,000 FE reads
  exact 500000 at the cable while the channel and a writer's probe read 15.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The part is multipart data in the cable block entity, drawn by the multipart renderer | saved in the cable block entity (`machine_<face>`), overlaid on the state parts; no part model on the cable | a seventh `part_<face>` state value is 117,649 states > the pin's 65,536 block limit (measured gate census); the slice-6 `status` precedent, larger — the part is invisible on the cable |
| The aspect is picked in the part screen with a variable card | saved `aspect_<face>` name set by the operator command; a placed part defaults to `amount` | the part screen is gap 3; a default keeps the item usable without it |
| The reader's value is the bound aspect's typed value on the network's variable system | the amount aspect's exact FE is the `info` readout, and its 0..15 clamp joins the one strongest-reading channel | one integer channel per network (slice 1); per-part typed channels are gap 8 |
| Twenty-eight Machine Reader aspects (energy booleans, `capacity`, `fillratio`, temperature/recipe/operator families) | `amount` only | the brief's minimum; `capacity` is refused by name, and the typed families stand blocked |
| Battery capacity is a persisted per-stack value (denser stacks carry more), placed from the held item; a creative battery holds `Integer.MAX_VALUE` | one declared 1,000,000 FE buffer (upstream's default) | the pin buffer declaration is one fixed capacity per block; variable-capacity stacks have no surface |
| The battery drains to neighbours under a redstone signal (`Ticker`), and fills from neighbouring storages through its network | no tick drain or fill; charge is the operator `battery` command through the capability insert | the brief's minimum is buffer + charge/read; the auto-export ticker is a later machines slice |
| A broken battery drops with its charge (`copy_energy_battery_data` loot function) | self-drop loot only; the charge is lost on break | the loot function is Java-side with no pin surface (the `block_drops` route other ports use is a later slice) |
| Battery recipe: crystallized menril block + redstone storage block | not carried | `crystalized_menril_block` is not carried (menril chain, gap 5) |
| Machine Reader aspects are active only with a card | active while the channel is > 0, like slices 1–6's parts | no card layer in this slice |

### Coverage (slice 7)

| family in the jar | state | where |
|---|---|---|
| `energy_battery` block + declared buffer + block entity | **tested** | e2e W (setblock place, `info` exact 0 fresh) |
| battery charge through the `ENERGY` capability insert, parsed | **tested** | e2e W (`battery … 500000` → reply `energy 500000`; over-charge 2000000 → clamped `energy 1000000`) |
| `part_machine_reader` item + part placement (saved-flag encoding) | **tested** | e2e W (operator `part … machine_reader`, `info` reports `east=machine_reader` via the parts line) and W2 (right-click places it, `info` reports `west=machine_reader`) |
| aspect `amount`, exact above the clamp | **tested** | e2e W (`energies east=amount:500000`, cable value 15, probe 15, lamp lit; at capacity exact `amount:1000000`, channel/probe 15) |
| empty-battery differential | **tested** | e2e W (fresh battery: exact `amount:0`, channel/probe 0, lamp dark, battery `energy 0`) |
| `/integrateddynamics aspect` on a machine face | **tested** | e2e W (`aspect amount` accepted and reported; `capacity` refused by name) |
| `/integrateddynamics battery` refusals | **tested** | e2e W (a cable position and a non-numeric amount refused by name; stored charge unchanged) |
| `/integrateddynamics info` aspects + energies lines, battery readout | **tested** | e2e W (parsed exact FE every read) |
| aspects `capacity`, `fillratio`, the eight energy booleans, temperature/recipe/operator machine aspects | **not ported** | `capacity` is refused by name in e2e W; `fillratio` (double) and the operator (object) aspects need typed values |
| battery auto-export ticker, network fill, variable-capacity stacks, creative battery, charge-preserving drop | **not ported** | see deviations; the buffer/charge/read minimum is this slice |
| the Machine Reader and Energy Battery recipes | **not carried** | the part recipe needs `variable_transformer_input` (gap 1); the battery recipe needs the uncarried crystallized menril block (gap 5) |

### Red → green (slice 7, TDD)

1. **Red** `runtime::tests::a_machine_reader_is_a_known_part` (and its four
   siblings) on the 0.2.7 manifest: `error[E0599]: no variant … MachineReader`
   ×3, `error[E0433]: cannot find type MachineAspect` ×14,
   `error[E0425]: cannot find function machine_reading` /
   `battery_energy_per_tick` (30 errors, exit 101, forwarded —
   `sdk-test-red-forwarded.log`). **Green**: `Part::MachineReader`,
   `MachineAspect::Amount`, `machine_reading` / `machine_redstone_level`,
   `BATTERY_CAPACITY` / `battery_energy_per_tick`, 43 tests pass forwarded.
   Two glue corrections on the way, both forwarded-logged: an `E0502` on the
   battery reply (host borrowed for the reply and the read in one call —
   compute-then-reply) and a clippy `question-mark` (the `let…else` in the
   machine placement became `?`).

## Slice 8: the Coal Generator

**Chosen from** gap 2/6 (the other machine whose stored FE the Machine Reader
can now face), gate-first at pin `11cd443` (logged in
`ports/_shared/evidence/integrateddynamics-coalgenerator/gate.log`). Upstream
at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`):
`BlockEntityCoalGenerator.java` persists only `currentlyBurningMax` and
`currentlyBurning` (:48-51) and stores **no** energy — its `IEnergyStorage`
stub answers 0/false everywhere (:141-169) and each burning tick pushes
20 FE (`ENERGY_PER_TICK` :43-46, config default 20) to its network or
neighbours (:113-135, :182-212). Fuel time is the item's smelting burn time
(:137-139; coal = 1600 ticks), the first tick after a fuel item loads
generates 0 and later ticks generate 20 each (:197-209), and burning pauses
while energy cannot be added (:182-196). The pin declares the battery shape
slice 7 proved: `Registrar::block_energy` with a `ModEnergyBuffer` whose
amount lives in the block entity's saved compound as the int `energy`; a
buffer with no insert faces and extract faces on every side still answers
`amount` per side through the `ENERGY` capability. Census (recounted before
any e2e): cable 46,656 states unchanged (the Machine Reader stays the
saved-flag encoding), the generator block 1 state (stone template, no
facing/lit properties), all within the 65,536-state block limit. String and
list stay `blocked(typed-value: value-types)` and were not attempted.

### What the slice does

- **`integrateddynamics:coal_generator`** — the jar's Generator block (its
  orientable block model, item model, front/side textures and self-drop loot
  carried; lang "Generator"), with a block entity holding the saved `energy`
  int, the fuel slot (`fuel`, cap 64) and burn progress
  (`burning`/`burning_max`), and a declared `block_energy` buffer: capacity
  32,000 FE (exactly one coal's 1600 ticks x 20 FE, derived from upstream's
  constants), max insert 0 with no insert faces (upstream receives nothing),
  max extract 20 per call with extract faces on every side (the handler
  answers per side, so the Machine Reader reads it). `/integrateddynamics
  info <pos>` on a generator reports `energy N fuel N burning B/M` exact.
- **Fuel insert** — right-clicking the generator with coal puts one coal in
  the slot (consumed outside creative; a full slot refuses), and
  `/integrateddynamics fuel <pos> <count>` (operator-only) inserts coal
  clamped to the 64 cap, replying with the parsed readout. Coal only.
- **Burn tick** — the generator's block-entity tick queues it; at
  `level_tick_post`, before the cable recompute of the same tick, the burn
  runs: a full buffer pauses both load and burn (upstream's can-add gate
  mapped to buffer room), a burning coal adds 20 FE and one burning tick
  (a finished coal resets to idle), and an idle generator with fuel loads
  one coal (its smelting duration resolved from the pin's `item_burn_time`,
  falling back to the vanilla 1600) generating nothing that tick.
- **Through the cable network** — no reader code changed: the facing Machine
  Reader reads the generator's buffer through the same `ENERGY` route as
  the battery, reports the exact generated FE unclamped in
  `energies east=amount:N`, and the channel clamps to 15, exactly as in
  slice 7.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| Stores 0 FE and pushes 20 FE/tick to its ID network or neighbours; a facing Machine Reader reads amount 0 | generated FE accumulates in the declared 32,000 FE buffer, which the facing Machine Reader reads exact | the brief's minimum shape (the battery route slice 7 proved); push-to-neighbours and the network element have no pin surface in this slice |
| Fuel slot is a GUI container slot (any fuel, lava-bucket remainder kept) | coal only, by right-click (`fuel <count>` harness command); no menu/screen | the screen is gap 3; other fuels and remainders are not carried |
| Block states `facing` x `lit` (8 states); `lit` mirrors burning | no state properties (1 state), the variablestore/battery pattern; the `_on` model is not carried | orientation/lit are cosmetic here and the census keeps the block at 1 state |
| Burn/load pause while neighbours/network cannot take 20 FE | pause while the 32,000 buffer cannot take 20 more | the same gate mapped to the buffer (see the stored-FE deviation) |
| Recipe: shapeless energy battery + furnace | not carried | the harness has no crafting-table assertion surface (headless click-slot needs a renderer) |
| A broken generator's contents | self-drop loot only | as the battery's charge-preserving drop (slice 7) |

### Coverage (slice 8)

| family in the jar | state | where |
|---|---|---|
| `coal_generator` block + declared buffer + block entity | **tested** | e2e X (setblock place, `info` exact `energy 0 fuel 0 burning 0/0` fresh) |
| coal fuel insert, parsed (operator command) | **tested** | e2e X (`fuel … 1` → reply `energy 0 fuel 1 burning 0/0`) |
| coal fuel insert by right-click | **tested** | e2e X2 (click reply `coal in the Coal Generator (fuel 1)`; the coal then loads, `burning` max 1600, `energy` exactly 20 x burning) |
| burn arithmetic (load tick 0, then 20 FE/tick) | **tested** | e2e X (mid-burn `energy 900 fuel 0 burning 45/1600`: 900 = 20 x 45) |
| one coal fully burned, exact generation | **tested** | e2e X (burns out to `energy 32000 fuel 0 burning 0/0`, still 32000 after further ticks: the buffer is full) |
| Machine Reader `amount` on the generator, exact + clamped | **tested** | e2e X (`energies east=amount:32000`, cable value 15, probe 15, lamp lit) |
| unfuelled generator differential | **tested** | e2e X (fresh generator: exact `amount:0`, channel/probe 0, lamp dark, generator `energy 0`) |
| `/integrateddynamics fuel` refusals | **tested** | e2e X (`no Coal Generator there` on a cable, `invalid coal generator fuel: lots`, stored 32000 FE unchanged) |
| `/integrateddynamics aspect` on the facing machine face | **tested** | e2e X (`aspect amount` accepted and reported) |
| cable network, readers and Energy Battery (slices 1–7) | **tested same run** | e2e A–G, Q/R/S, T, U/U2, V/V2, W/W2, H–P on the 0.2.8 bytes |
| other fuels (charcoal, wood, lava bucket + remainder), push-to-neighbours/network element, GUI screen, `facing`/`lit` states | **not ported** | see deviations; coal is the gated minimum |
| machine aspects `capacity`, `fillratio`, booleans, temperature/recipe/operator families | **not ported** | `capacity` is refused by name in e2e W; typed aspects stand blocked |
| the Coal Generator recipe | **not carried** | no crafting assertion surface in this harness (see deviations) |
| string/list and every other typed value | **blocked(typed-value: value-types)** | unchanged; refused by name in e2e S |

### Red → green (slice 8, TDD)

Adopted from the predecessor session and re-verified on the final bytes:
**red** `sdk-test-red-forwarded.log` (in
`ports/_shared/evidence/integrateddynamics-coalgenerator/`) — the
`CoalGenerator` tests against the 0.2.8 manifest failed with 27 errors
(`E0433`/`E0425`, exit 101, forwarded with `BUILD_LOCAL` unset). **Green**:
`CoalGenerator` + `GENERATOR_FE_PER_TICK`/`GENERATOR_CAPACITY`/
`GENERATOR_FUEL_MAX`/`COAL_BURN_TICKS`, the generator block, buffer
declaration, fuel insert and burn tick — 47 tests pass forwarded on the
final sources (`sdk-test-forwarded3.log`; the `env -C` form failed exit 125
forwarded first, the slice-6 precedent, then the port-cwd form ran).
Adoption note: this session re-ran the test step because the predecessor's
green log predates its scoped-local `cargo fmt` (forwarded `--check` had
failed exit 1 with diffs, `sdk-fmt-forwarded.log`, then scoped-local fmt
clean, `sdk-fmt-local.log`); the forwarded `--check` is clean on the final
bytes (`sdk-fmt-forwarded2.log`).

## Slice 9: the Machine Reader capacity aspect (recut at `7ec3f5b`)

**Recut first, stated expressly: recut + capacity are ONE slice.** The package moved
from `11cd443` (0.2.8) to the 2026-12-14 campaign pin
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.109, as the first step of this
slice (owner override dispatched during repin adoption in flight:
`var/migration/repin-execution-7ec3f5b.md` did not exist at dispatch — it landed
mid-slice and was read; local pin `ports/_shared/pins/horizon-7ec3f5b` + SDK
`ports/_shared/sdk/7ec3f5b` verified locally). Recut proof before any new behaviour:
manifest pin changed only, forwarded `cargo horizon-mod build` first failed on the
remote's stale tool (`calls.json: unknown asset kind "calls"`, exit 1 —
`build-recut-forwarded.log`), scoped-local with a tool built once from the pin
checkout also failed identically (old PATH tool), then the pin-built tool fetched
SDK `7ec3f5b` and built (`build-recut-local2.log`); unchanged sources then passed
forwarded `cargo test` at the new pin — **47 passed** (`sdk-test-recut-forwarded.log`).
No runtime signature broke at `7ec3f5b`, so no glue adaptation was needed for the
recut itself. Census rechecked (no blockstates touched): cable 46,656 + battery 1 +
generator 1 + variablestore 1 states, all within the 65,536-state limit; the capacity
aspect adds no state (the aspect name is already saved per face).

**Chosen from** gap 2 (the Machine Reader aspects slice 7 deferred), gate-first
(logged in `ports/_shared/evidence/integrateddynamics-capacityaspect/gate.log`).
Upstream at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`),
re-cited this slice: `Aspects.java:597` reads the target's
`Capabilities.EnergyStorage.BLOCK` on the part's side; `:639-642`
`INTEGER_ENERGYSTORED` is property `amount` (`getEnergyStored()` or 0); **`:643-647`
`INTEGER_ENERGYCAPACITY` is property `capacity` (`getMaxEnergyStored()` or 0)** —
refused by name since slice 7 (e2e W) until this slice. The pin answers the same
storage per side: the `ENERGY` capability's `EnergyHandler::capacity(host) -> u32`
(`energy_capability.rs:16`, beside `amount()`), backed by `energy_capacity(at)`
behind the same per-side `energy_buffer(at)` gate as the amount read (a side that
reaches a fill or a drain; the battery reaches both ways on every face, the
generator by its extract faces). String and list stay
`blocked(typed-value: value-types)` and were not attempted.

### What the slice does

- **`capacity` aspect** per Machine Reader face, saved as `aspect_<face>` like
  `amount` (a placed part still defaults to `amount`; `/integrateddynamics aspect
  <pos> <face> capacity` selects it, operator-only, and `fillratio` is now the
  refused-by-name example). The reading is upstream's maximum stored energy
  through the `ENERGY` handler's `capacity()` on the target's side toward the
  cable; no storage there reads 0.
- **Same channel rule as slices 1–8**: the exact capacity is reported unclamped
  by `/integrateddynamics info` as an `energies east=capacity:N` line (and the
  aspect joins the `aspects` line), while its 0..15 clamp feeds the one
  strongest-reading channel: a charged battery reads exact `capacity:1000000`
  at the cable with channel/probe 15, and the generator reads exact
  `capacity:32000`. Reselecting `amount` reads the exact stored FE again on
  both faces (`amount:1000000` battery, `amount:32000` generator).
- **Runtime**: `MachineAspect::Capacity` beside `Amount`;
  `machine_reading(aspect, stored, capacity)` takes both handler answers so
  each aspect reads its own exact half.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The generator's `IEnergyStorage` stub answers capacity 0 | the facing Machine Reader reads the declared buffer capacity 32,000 exact | slice 8's recorded deviation carried over: generated FE accumulates in the declared buffer whose capacity this aspect reads |
| The aspect is picked in the part screen with a variable card | saved `aspect_<face>` name set by the operator command; a placed part defaults to `amount` | the part screen is gap 3; a default keeps the item usable without it |
| The reader's value is the bound aspect's typed value on the network's variable system | the capacity's exact FE is the `info` readout, and its 0..15 clamp joins the one strongest-reading channel | one integer channel per network (slice 1); per-part typed channels are gap 8 |
| Twenty-eight Machine Reader aspects | `amount` + `capacity` | the brief's minimum; `fillratio` (double) and the operator (object) aspects need typed values, the eight energy booleans stand |

### Coverage (slice 9)

| family in the jar | state | where |
|---|---|---|
| aspect `capacity` on the Energy Battery, exact unclamped | **tested** | e2e W (`energies east=capacity:1000000` on a charged battery, cable value 15, probe 15, lamp lit) |
| aspect `capacity` on the Coal Generator, exact | **tested** | e2e X (`energies east=capacity:32000`, cable value 15, probe 15, lamp lit) |
| aspect `amount` still exact after reselecting it | **tested** | e2e W (`amount:1000000`) and X (`amount:32000`) after the capacity reads |
| `/integrateddynamics aspect` capacity selection + `fillratio` refusal | **tested** | e2e W/X (`aspect capacity` accepted and reported; `fillratio` refused by name in W) |
| recut at `7ec3f5b`, unchanged behaviour | **tested** | recut proof above (47 tests + build at the new pin before the aspect), then every leg below on the 0.2.9 bytes |
| cable network, readers, battery, generator (slices 1–8) | **tested same run** | e2e A–G, Q/R/S, T, U/U2, V/V2, W/W2, X/X2, H–P on the 0.2.9 bytes |
| aspects `fillratio`, the eight energy booleans, temperature/recipe/operator machine aspects | **not ported** | `fillratio` is refused by name in e2e W; typed aspects stand blocked |
| string/list and every other typed value | **blocked(typed-value: value-types)** | unchanged; refused by name in e2e S |

### Red → green (slice 9, TDD)

1. **Red** (on the recut manifest, before the aspect): the new capacity tests
   against `MachineAspect`/`machine_reading` failed forwarded with
   `error[E0599]: no variant … Capacity` and `error[E0061]: this function takes
   2 arguments but 3 arguments were supplied`, exit 101
   (`sdk-test-red-forwarded.log`). **Green**: `MachineAspect::Capacity` +
   `machine_reading(aspect, stored, capacity)`, the `ENERGY` handler's
   `capacity()` read per side in the recompute and the `energies` line —
   **48 tests pass forwarded** (`sdk-test-final-forwarded.log`, re-run after
   `cargo fmt`).

### In-game legs (slice 9)

Launcher 0.2.109 refuses the `7ec3f5b` SDK index itself (`calls.json: unknown
asset kind "calls"`, exit 10 — the repin execution doc §4; forwarded launcher
build failed exit 127 then 7 first, `launcher-build-forwarded{,2}.log`, local
0.2.109 exit 10, `launcher-build-local.log`). The modded game was therefore
built with the pin-built launcher (`HORIZON_LAUNCHER_OVERRIDE=
ports/_shared/bin/launcher-pinbuilt-7ec3f5b/horizon-launcher`, exit 0,
`launcher-build-pinbuilt-local.log`; local queue at that step 5/5 running,
18 waiting — the launcher build is the local-by-design category). Legs in
`ports/_shared/evidence/integrateddynamics-capacityaspect/` (copies as
`e2e-capacityaspect-*.log` in `repin-11cd443/`):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-default.log` | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U/U2, V/V2, W (battery `capacity:1000000` exact, channel/probe 15), X (generator `capacity:32000` exact), X2, H–P — same run |
| selftest: `SELFTEST=K` (phase W demands capacity 1000001) | `e2e-selftest-k.log` | **FAIL** `W (battery capacity exact): the exact energy capacity is 1000000, expected 1000001` + `EXIT:1` |
| selftest: `SELFTEST=J` (phase X demands capacity 32001) | `e2e-selftest-j.log` | **FAIL** `X (generator capacity exact): the exact energy capacity is 32000, expected 32001` + `EXIT:1` |
| control: same Nightly **without** the package (shared pair, then `GAME=$CONTROL_GAME`) | `e2e-control-local.log`, `e2e-control-launcherenv.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` (both) |
| forwarded e2e attempts | `e2e-forwarded.log` (exit 127, relative path), `e2e-forwarded2.log` (`missing horizon-client` + `EXIT:1`), `e2e-control.log` (far-side stale resources, `fluid_state_definitions Missing`, `EXIT:3`) | the local legs above passed |

## Slice 10: the Machine Reader energy booleans

**Chosen from** gap 2's remainder after `amount` (slice 7) and `capacity`
(slice 9), gate-first (logged in
`ports/_shared/evidence/integrateddynamics-energybooleans/gate.log`, verdict
EXPRESSIBLE). Upstream at tag `1.21.1-1.38.2` (commit
`807508c12286c26dd7d97b059bdb450f18af6ca8`), re-cited this slice:
`Aspects.java:626-629` `BOOLEAN_ISENERGYFULL` is property `isfull`
(`getEnergyStored() == getMaxEnergyStored()`), `:630-633` `isempty` is
`getEnergyStored() == 0`, `:634-637` `isnonempty` is `getEnergyStored() != 0`,
each on the per-side `EnergyStorage` (`:597`). The pin answers the same two
numbers per side through slice 9's `energy_at` route (`amount()` +
`capacity()` on the `ENERGY` handler), so the three booleans are pure
functions of answers already read — no new state (the aspect name is already
saved per face), no new pin surface.

### What the slice does

- **`isfull`/`isempty`/`isnonempty` aspects** per Machine Reader face,
  selected by `/integrateddynamics aspect <pos> <face> <name>` like `amount`
  and `capacity`. `machine_reading` returns upstream's boolean redstone form
  (15/0), so the `energies east=<name>:N` readout parses exact 15/0 and the
  channel clamp keeps 15/0: empty battery `isempty:15` with `isfull:0` and
  `isnonempty:0`; full battery (1,000,000 FE) `isfull:15` and `isnonempty:15`
  with `isempty:0`; generator at its full 32,000 reads the same trio.
- **Runtime**: `MachineAspect::IsFull`/`IsEmpty`/`IsNonEmpty` beside
  `Amount`/`Capacity`, with `isfull = capacity > 0 && stored == capacity`,
  `isempty = capacity > 0 && stored == 0`, `isnonempty = stored != 0`.
- **Still refused by name**: `caninsert`, `canextract`, `isenergy`,
  `isreceiver`, `isprovider` (the pin handler exposes amount/capacity reads
  and transactional insert/extract, but no can-receive/can-extract/simulate
  query) and `fillratio` (double). String/list stay
  `blocked(typed-value: value-types)`.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| A present storage with max == stored == 0 reads isfull and isempty both true; an absent storage reads all three false | `energy_at` answers (0,0) for both cases, so both read false | absent matches upstream exactly; every buffer this package declares has capacity > 0 (battery 1,000,000, generator 32,000), so present-buffer behaviour matches exactly too. The only divergence is a hypothetical present 0-capacity buffer, pinned by a unit test on the (0,0) input |
| The reader's value is the bound aspect's typed boolean on the network's variable system | the boolean's exact 15/0 is the `info` readout, and 15/0 joins the one strongest-reading channel | one integer channel per network (slice 1); per-part typed channels are gap 8 |
| Generator scope | the full-state boolean trio is asserted in game (generator at 32,000 = its capacity); a mid-burn partial is not separately asserted | recorded scope in the gate log; the partial case is covered by the pure-function unit test |

### Coverage (slice 10)

| family in the jar | state | where |
|---|---|---|
| aspect `isempty`/`isfull`/`isnonempty` on the empty Energy Battery, exact | **tested** | e2e W (`energies east=isempty:15` channel/probe 15 lamp lit; `isfull:0` and `isnonempty:0` dark) |
| aspect `isfull`/`isempty`/`isnonempty` on the full battery (1,000,000 FE), exact | **tested** | e2e W (`isfull:15`, `isnonempty:15`, `isempty:0`, channel/probe exact) |
| aspect trio on the Coal Generator at full 32,000, exact | **tested** | e2e X (`isfull:15`, `isempty:0`, `isnonempty:15`, channel/probe exact) |
| `/integrateddynamics aspect` boolean selection | **tested** | e2e W/X (`aspect isempty`/`isfull`/`isnonempty` accepted and reported) |
| aspects `caninsert`/`canextract`/`isenergy`/`isreceiver`/`isprovider`/`fillratio` | **refused by name (unchanged)** | e2e W refuses `caninsert` (and `fillratio` since slice 9); the handler exposes no such query at this pin |
| cable network, readers, battery, generator (slices 1–9) | **tested same run** | e2e A–G, Q/R/S, T, U/U2, V/V2, W/W2, X/X2, H–P on the 0.2.10 bytes |
| string/list and every other typed value | **blocked(typed-value: value-types)** | unchanged; refused by name in e2e S |

### Red → green (slice 10, TDD)

1. **Red**: the new boolean tests against `MachineAspect`/`machine_reading`
   failed forwarded with `error[E0599]: no variant … IsFull/IsEmpty/IsNonEmpty`,
   exit 101 (`sdk-test-red-forwarded.log`). **Green**: the three arms beside
   `Amount`/`Capacity` — **49 tests pass** (`sdk-test-final-forwarded.log`;
   re-run fresh forwarded as `finish-unit-forwarded.log`).

### In-game legs (slice 10)

Launcher 0.2.109 refuses the `7ec3f5b` SDK index (exit 10, slice 9 record);
the modded game was built with the pin-built launcher
(`HORIZON_LAUNCHER_OVERRIDE=ports/_shared/bin/launcher-pinbuilt-7ec3f5b/horizon-launcher`,
`launcher-build-pinbuilt-local.log`; forwarded launcher attempt
`launcher-build-forwarded.log` exit 7). Legs in
`ports/_shared/evidence/integrateddynamics-energybooleans/` as `finish-e2e-*.log`:

| Leg | Log | Result |
|---|---|---|
| package leg | `finish-e2e-default.log` | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U/U2, V/V2, W (empty `isempty:15`/`isfull:0`/`isnonempty:0`, full `isfull:15`/`isempty:0`/`isnonempty:15`, channel/probe exact), X (generator trio at 32,000), X2, H–P — same run |
| selftest: `SELFTEST=B` (empty-battery isempty channel demands 14) | `finish-e2e-selftest-b.log` | **FAIL** `W (empty isempty channel): the cable's value is 15, expected 14` + `EXIT:1` |
| selftest: `SELFTEST=D` (full-battery isfull channel demands 14) | `finish-e2e-selftest-d.log` | **FAIL** `W (full isfull channel): the cable's value is 15, expected 14` + `EXIT:1` |
| control: same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `finish-e2e-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempt | `finish-e2e-forwarded.log` | `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |

The predecessor's first default log (`e2e-default.log` in the same evidence
dir) ended `FAIL: W: the aspect command did not report amount: no reply` +
`EXIT:1`: a harness bug, not a product failure. The harness re-selected the
already-selected `amount` aspect, whose same-value block-entity merge the pin
answers `Ok(false)` (no change), so the product replied "the aspect could not
be set" and the harness pattern missed that reply form. The empty-battery
boolean assertions in that same log had already passed exact. The harness fix
removes the two redundant no-op reselects (W and X); every parsed value
assertion is unchanged, and the fresh default leg above supersedes that log.
Package bytes are unchanged by the harness fix (0.2.10,
sha256 `ae7f4486a172aadceb2f5ad67c4e8888057eacf6e0fc968f012626d735fbbd5c`).

## Slice 11: the Machine Reader `fillratio` aspect

**Chosen from** gap 2's remainder after `amount` (slice 7), `capacity`
(slice 9) and the booleans (slice 10), gate-first (logged in
`ports/_shared/evidence/integrateddynamics-fillratio/gate.log`, verdict
EXPRESSIBLE). Upstream at tag `1.21.1-1.38.2` (commit
`807508c12286c26dd7d97b059bdb450f18af6ca8`), re-read this slice from the clone:
`Aspects.java:648-657` `DOUBLE_ENERGYFILLRATIO` is property `fillratio` —
null storage reads 0.0, capacity 0 reads 0.0, otherwise stored / capacity as
a double, over the same per-side `EnergyStorage` (`:597`) the earlier aspects
read. The pin answers the same pair through slice 9's `energy_at` route, so
the ratio is a pure function of answers already read: no new state (the
aspect name is already saved per face), no new pin surface.

### What the slice does

- **`fillratio` aspect** per Machine Reader face, selected by
  `/integrateddynamics aspect <pos> <face> fillratio` like the others. The
  `info` readout prints the exact quotient (`energies east=fillratio:0.5` at
  500,000 of 1,000,000 FE, `fillratio:1` full, `fillratio:0` empty, generator
  `fillratio:1` at 32,000) in Rust f64 Display — the same shortest round-trip
  spelling as upstream's `Double.toString`, except integral values print
  without a decimal point (recorded deviation below). The one-integer channel
  carries the documented analog clamp round(ratio × 15): 0 empty, 8 at half
  (probe 8), 15 full.
- **Runtime**: `MachineAspect::FillRatio` beside the slice 7/9/10 aspects;
  `machine_fill_ratio(stored, capacity)` is upstream's formula including both
  0.0 edges (capacity 0, absent storage via the (0,0) answer), so there is no
  divergence on any input. `machine_reading` returns the channel clamp for
  this aspect; the exact quotient is printed by `energies_line`.
- **Still refused by name**: `caninsert`, `canextract`, `isenergy`,
  `isreceiver`, `isprovider` (the pin handler has no such query). String/list
  and the double's typed-value network use stay
  `blocked(typed-value: value-types)`.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| A double aspect's value is a typed value; the redstone writer accepts only boolean/integer/pulse aspects, so a double cannot drive redstone | the exact quotient is the `info` readout; the channel carries round(ratio × 15) | this port has one integer channel per network; the analog clamp is the closest integer rendering, stated in the gate log |
| `Double.toString` spells integral doubles `1.0`/`0.0` | Rust f64 Display spells them `1`/`0` (halves and fractions spell identically) | the readout is this port's harness line, like its integer lines; the typed value (the f64 quotient) is identical |

### Coverage (slice 11)

| family in the jar | state | where |
|---|---|---|
| aspect `fillratio` on the Energy Battery at 500,000 FE, exact | **tested** | e2e W (`energies east=fillratio:0.5`, channel/probe 8, lamp lit; `amount:500000` exact either side of it) |
| aspect `fillratio` empty (`0`) and full (`1`) on the battery, exact | **tested** | e2e W (`fillratio:0` channel 0 dark; `fillratio:1` channel/probe 15 lit) |
| aspect `fillratio` on the Coal Generator at full 32,000, exact | **tested** | e2e X (`energies east=fillratio:1`, channel/probe 15) |
| `/integrateddynamics aspect` fillratio selection | **tested** | e2e W/X (`aspect fillratio` accepted and reported; the refusal example is now `caninsert`) |
| aspects `caninsert`/`canextract`/`isenergy`/`isreceiver`/`isprovider` | **refused by name (unchanged)** | e2e W refuses `caninsert` by name; the handler exposes no such query at this pin |
| cable network, readers, battery, generator, capacity, booleans (slices 1–10) | **tested same run** | e2e A–G, Q/R/S, T, U/U2, V/V2, W/W2, X/X2, H–P on the 0.2.11 bytes |
| string/list and every other typed value (including fillratio as a typed network value) | **blocked(typed-value: value-types)** | unchanged; refused by name in e2e S |

### Red → green (slice 11, TDD)

1. **Red**: the new fillratio tests failed forwarded with
   `error[E0599]: no variant … FillRatio` and `error[E0425]: cannot find
   function machine_fill_ratio`, exit 101 (`sdk-test-red-forwarded.log`).
   **Green**: `MachineAspect::FillRatio` + `machine_fill_ratio` +
   `machine_reading` clamp arm + the `energies_line` exact-quotient spelling
   — **50 tests pass forwarded** (`sdk-test-final-forwarded.log`).

### In-game legs (slice 11)

Launcher 0.2.109 refuses the `7ec3f5b` SDK index (exit 10, slice 9 record;
forwarded launcher build exit 7, `launcher-build-forwarded.log`). The modded
game was built with the pin-built launcher
(`HORIZON_LAUNCHER_OVERRIDE=ports/_shared/bin/launcher-pinbuilt-7ec3f5b/horizon-launcher`,
`launcher-build-pinbuilt-local.log`, exit 0). Legs in
`ports/_shared/evidence/integrateddynamics-fillratio/` as `e2e-*.log`
(copies as `e2e-fillratio-*.log` in `evidence/integrateddynamics/`):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-default.log` | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U/U2, V/V2, W (battery `fillratio:0.5` exact at 500,000 with channel/probe 8, capacity/amount/booleans exact, `caninsert` refused), X (generator `fillratio:1` at 32,000), X2, H–P — same run |
| selftest: `SELFTEST=R` (half-battery ratio demands 0.6) | `e2e-selftest-r.log` | **FAIL** `W (half fillratio exact): the exact fillratio is 0.5, expected 0.6` + `EXIT:1` |
| selftests: `SELFTEST=B` / `SELFTEST=D` (slice 10 boolean inversions) | `e2e-selftest-b.log`, `e2e-selftest-d.log` | **FAIL** `the cable's value is 15, expected 14` + `EXIT:1` (both, on the new bytes) |
| control: same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempt | `e2e-forwarded.log` | `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |

## Slice 12: the Fluid Reader remaining aspects

**Chosen from** gap 2's fluid remainder (slice 6 deferred all but `amount`),
gate-first (logged in
`ports/_shared/evidence/integrateddynamics-fluidaspects/gate.log`). The gate
question was whether the pin's fluid handler exposes capacity beside amount:
it does — `ResourceHandler<FluidResource>` answers `size()`, `resource()`,
`amount()` and a resource-relative `capacity(index, &resource)` — so the
slice is EXPRESSIBLE with one stated scope limit (below). Upstream at tag
`1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`), re-read
this slice: `Aspects.java:284-370` (`Read.Fluid`): `full` (every tank full),
`empty`, `nonempty`, `applicable` (tanks > 0), integers `amount` (carried),
`totalamount` (saturating sum), `capacity` (tank 0), `totalcapacity`,
`tanks`, and double `fillratio` (activatable amount/capacity, no capacity-0
guard upstream).

### What the slice does

- **Nine aspects** per Fluid Reader face beside `amount`: `totalamount`,
  `capacity`, `totalcapacity`, `tanks`, `full`, `empty`, `nonempty`,
  `applicable`, `fillratio`, selected by the operator aspect command.
  Readings are pure functions of per-tank (amount, capacity) pairs from the
  same per-side `FLUIDS` handler: totals saturate at `i32::MAX` like
  upstream's int sums; booleans read exact 15/0; `fillratio` prints the
  exact quotient in the info readout (`fillratio:0.333` at cauldron level 1,
  `:1` full, `:0` empty) with the channel at round(ratio × 15) (5 at level
  1), as slice 11's machine fillratio does.
- **Runtime**: `FluidAspect` grows to the ten aspects above;
  `fluid_reading(aspect, tanks)` takes (amount, capacity) pairs and
  `fluid_fill_ratio` carries the quotient; `fluid_tanks` in support reads
  the pairs (capacity through the held resource).
- **Still refused by name**: `fluidstacks`, `capacities`, `fluid`, `block`
  (list/object typed values, `blocked(typed-value: value-types)`).

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| `getTankCapacity(i)` is resource-independent: an empty cauldron reads capacity 1000 | an empty tank's capacity/totalcapacity read 0 | the pin's capacity read is resource-relative (`capacity(index, &resource)`); an empty tank has no resource to ask with. Booleans and the ratio still match upstream on every cauldron state (empty tank: full false, fillratio 0.0 = 0/1000) |
| `fillratio` with capacity 0 reads NaN (0/0) | reads 0.0 | slice 11's guard carried over; no tank this package reaches divides by a positive capacity except filled ones |
| Zero tanks: `full` reads true vacuously | reads false | an absent handler contributes no tanks here; `applicable` still reads false as upstream's empty handler does |
| `empty` can read true with fluid in a 0-capacity tank (its per-tank test) | any amount > 0 reads not-empty | the amount-only test is the behaviour the aspect names; no declared tank reaches the edge |

### Coverage (slice 12)

| family in the jar | state | where |
|---|---|---|
| aspect `amount`/`capacity`/`totalcapacity`/`totalamount`/`tanks` on the cauldron, exact | **tested** | e2e V (`amount:333`/`1000`/`0`, `capacity:1000`, `totalcapacity:1000`, `tanks:1`, `totalamount:0` at empty) |
| booleans `empty`/`nonempty`/`full`/`applicable` exact at empty, level 1 and level 3 | **tested** | e2e V (empty: `empty:15`, `applicable:15`, `nonempty:0`, `full:0`; level 3: `full:15`) |
| aspect `fillratio` exact (`0.333`/`1`/`0`) | **tested** | e2e V (channel 5 at level 1, 15 at level 3, 0 empty) |
| capacity aspects on an empty tank | **tested, resource-relative scope** | e2e V asserts the level-0 differential through the booleans/ratio; capacity of the empty tank reads 0 by the gate's stated scope (unit-pinned) |
| aspects `fluidstacks`/`capacities`/`fluid`/`block` | **blocked(typed-value: value-types)** | `fluidstacks` refused by name in e2e V |
| slices 1–11 (network, readers, battery, generator, capacity, booleans, fillratio) | **tested same run** | e2e A–U2, V2, W/W2, X/X2, H–P on the 0.2.12 bytes |

### Red → green (slice 12, TDD)

1. **Red**: new fluid tests failed forwarded with exit 101 (no variants,
   `&[u32]` vs pair mismatches, `sdk-test-red-forwarded.log`). **Green**:
   the ten-variant `FluidAspect`, pair-based `fluid_reading` and the
   `fluid_tanks` route — **51 tests pass forwarded**
   (`sdk-test-final-forwarded.log`).

### In-game legs (slice 12)

Launcher 0.2.109 refuses the `7ec3f5b` SDK index (forwarded launcher build
exit 7, `launcher-build-forwarded.log`); the modded game was built with the
pin-built launcher
(`HORIZON_LAUNCHER_OVERRIDE=ports/_shared/bin/launcher-pinbuilt-7ec3f5b/horizon-launcher`,
`launcher-build-pinbuilt-local.log`, exit 0). Legs in
`ports/_shared/evidence/integrateddynamics-fluidaspects/` as `e2e-*.log`
(copies as `e2e-fluidaspects-*.log` in `evidence/integrateddynamics/`):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-default.log` | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U/U2, V (cauldron `amount:333`, `capacity:1000`, `fillratio:0.333` channel 5, booleans exact at empty/level 1/level 3, `fluidstacks` refused), V2, W/W2, X/X2, H–P — same run |
| selftest: `SELFTEST=G` (level-1 ratio demands 0.334) | `e2e-selftest-g.log` | **FAIL** `V (level 1 fillratio exact): the exact fluid fillratio is 0.333, expected 0.334` + `EXIT:1` |
| control: same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempt | `e2e-forwarded.log` | `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |

## Slice 13: the Inventory Reader remaining aspects

**Chosen from** gap 2's inventory remainder (slice 5 carried only `count`),
gate-first (logged in
`ports/_shared/evidence/integrateddynamics-inventoryaspects/gate.log`). The
gate question was the pin `ITEMS` handler's size read: it exists —
slice 5's route already reads `handler.size()` and per-slot
`handler.amount(slot)` — so the slice is EXPRESSIBLE with no new surface.
Upstream at tag `1.21.1-1.38.2` (commit
`807508c12286c26dd7d97b059bdb450f18af6ca8`), re-read this slice:
`Aspects.java:398-481` (`Read.Inventory`): `full` (every slot nonempty;
null/absent reads true), `empty`, `nonempty`, `applicable` (non-null),
integers `count` (carried), `slots`, `slotsfilled`, and double `fillratio`
(filled/slots).

### What the slice does

- **Seven aspects** per Inventory Reader face beside `count`: `slots`,
  `slotsfilled`, `full`, `empty`, `nonempty`, `applicable`, `fillratio`,
  selected by the operator aspect command. Readings are pure functions of
  the per-slot counts slice 5 already reads: `slots` is the slice length,
  `slotsfilled` the nonzero entries, booleans exact 15/0, `fillratio` the
  exact quotient in the info readout (`fillratio:0.037037037037037035` at
  1 of 27 filled) with the channel at round(ratio × 15), slices 11–12 form.
- **Runtime**: `InventoryAspect` grows to the eight aspects above;
  `inventory_reading` gains the arms and `inventory_fill_ratio` carries the
  quotient. No support route change beyond the readout spelling.
- **Still refused by name**: `itemstacks` (list) and the item-stack slot
  (object), `blocked(typed-value: value-types)`.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| `applicable` is `inventory != null`: a present 0-slot handler reads true | reads false | an absent handler and a 0-slot handler both yield an empty count slice here; indistinguishable at this route (no container reached has 0 slots) |
| `fillratio` of a present 0-slot handler is 0/0 = NaN | reads 0.0 | the slices 11–12 guard; absent reads 0.0 exactly as upstream |

### Coverage (slice 13)

| family in the jar | state | where |
|---|---|---|
| aspect `slots` exact (27) on the chest | **tested** | e2e U (`inventories east=slots:27`) |
| aspect `slotsfilled` exact 0/1/2/27 across the fills | **tested** | e2e U (`slotsfilled:0` empty, `:1` at 7 items, `:2` at 25, `:27` all filled) |
| booleans `empty`/`nonempty`/`full`/`applicable` exact | **tested** | e2e U (empty: `empty:15`, `applicable:15`, `nonempty:0`, `full:0`; all-filled: `full:15`) |
| aspect `fillratio` exact quotient | **tested** | e2e U (`fillratio:0.037037037037037035` at 1/27 filled, channel/probe 1) |
| aspect `count` still exact (7/25/27/0) | **tested** | e2e U (existing assertions, SELFTEST=I intact) |
| aspects `itemstacks` / item-stack slot | **blocked(typed-value: value-types)** | `itemstacks` refused by name in e2e U |
| slices 1–12 (all readers, battery, generator, energy/fluid aspects) | **tested same run** | e2e A–T, U2, V/V2, W/W2, X/X2, H–P on the 0.2.13 bytes |

### Red → green (slice 13, TDD)

1. **Red**: new inventory tests failed forwarded exit 101 (no variants,
   `sdk-test-red-forwarded.log`). **Green**: the eight-variant
   `InventoryAspect` arms — **52 tests pass forwarded**
   (`sdk-test-final-forwarded.log`).

### In-game legs (slice 13)

Launcher 0.2.109 refuses the `7ec3f5b` SDK index (forwarded launcher build
exit 7, `launcher-build-forwarded.log`; local queue at that step 5/5
running, 7 waiting — compile steps forwarded first per the placement rule,
e2e legs scoped-local after their own forwarded attempts). The modded game
was built with the pin-built launcher
(`HORIZON_LAUNCHER_OVERRIDE=ports/_shared/bin/launcher-pinbuilt-7ec3f5b/horizon-launcher`,
`launcher-build-pinbuilt-local.log`, exit 0). Legs in
`ports/_shared/evidence/integrateddynamics-inventoryaspects/` as `e2e-*.log`
(copies as `e2e-inventoryaspects-*.log` in `evidence/integrateddynamics/`):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-default.log` | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U (chest `slots:27`, `slotsfilled` 0/1/2/27, booleans exact incl. `full:15` at 27 filled, `fillratio:0.037037037037037035`, `itemstacks` refused), U2, V/V2, W/W2, X/X2, H–P — same run |
| selftest: `SELFTEST=N` (empty boolean channel demands 14) | `e2e-selftest-n.log` | **FAIL** `U (empty boolean channel): the cable's value is 15, expected 14` + `EXIT:1` |
| selftest: `SELFTEST=I` (count channel demands 8) | `e2e-selftest-i.log` | **FAIL** `U (7 items channel): the cable's value is 7, expected 8` + `EXIT:1` |
| control: same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempts (default and control legs, each logged) | `e2e-forwarded.log`, `e2e-control-forwarded.log` | `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |

## Slice 14: the menril chain minimum (crystalized menril block)

**Chosen from** gap 5, gate-first (logged in
`ports/_shared/evidence/integrateddynamics-menril/gate.log`). Upstream chain
at tag `1.21.1-1.38.2`: menril sapling → tree (log/leaves) → squeezer
(log → 1000 mB menril resin, `recipe/squeezer/base/menril_resin_logs.json`)
→ drying basin (1000 mB resin → crystalized menril block, duration 150) →
crafting cycle block ↔ 9 chunks. The chunk item has been carried since
slice 1; this slice carries the block end of the cycle. Per-part gate
verdicts and the blocked list are in the gate log.

### What the slice does

- **`integrateddynamics:crystalized_menril_block`** — upstream's plain
  storage block (snow sound, strength 1.5: `BlockCrystalizedMenrilBlockConfig
  :17-20`), declared as content (horizon block declaration, cube_all model,
  upstream texture carried under the port's MIT asset precedent, self-drop
  loot table). No block entity, no new code path beyond the cycle constants.
- **Crafting cycle recipes** in the port's flat recipe form: nine chunks
  shaped into the block and the block shapelessly back into nine chunks
  (upstream `crystalized_menril_block.json` /
  `crystalized_menril_chunk.json`), joining the carried chunk item.
- **Runtime**: `CRYSTALIZED_MENRIL_BLOCK_ID` / `MENRIL_CHUNKS_PER_BLOCK`
  constants pinning the cycle numbers, with a conservation test.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The block is produced by the drying basin from menril resin; the tree/squeezer/basin are gap 6/worldgen | the block is declared content, obtainable in game by give; its production machines stand blocked per the gate | smallest honest gap-5 subset at this pin; no invented production route |
| Both cycle recipes craft in a crafting table | recipes land as data (package-inspected); the harness has no crafting-table assertion surface (recorded since slice 8; the cable recipe is likewise carried uncrafted) | deviation from the parity rule's letter, following the port's standing recipe precedent, stated here and in coverage |

### Coverage (slice 14, gap 5 per part)

| family in the jar | state | where |
|---|---|---|
| `crystalized_menril_chunk` item (carried since slice 1) | **tested** (fresh) | e2e Y (given x1 held, parsed exact from the inventory) |
| `crystalized_menril_block` place/readback/break | **tested** | e2e Y (placed state reads back bare, breaks to air) |
| chunk↔block crafting cycle recipes | **declared, not crafted in game** | both recipe files in the package (zip-listed in the slice report); no crafting-table surface in this harness — see deviations |
| block loot table | **declared** | self-drop loot table in the package (26.3 singular condition); creative break drops nothing to assert |
| menril sapling/tree (log, leaves, wood set, berries) | **blocked(worldgen/tree-growth)** | refused by name in e2e Y (`menril_sapling` unknown block type) |
| menril resin fluid + bucket | **blocked(no-squeezer-machine)** | production is gap 6's squeezer |
| squeezer / drying basin production of resin and block | **blocked(no-machine)** | gap 6; the machines' own slice gates them |
| slices 1–13 (all legs) | **tested same run** | e2e A–X2, Y, H–P on the 0.2.14 bytes |

### Red → green (slice 14, TDD)

1. **Red**: the cycle test failed forwarded exit 101 (no constants,
   `sdk-test-red-forwarded.log`). **Green**: the two constants —
   **53 tests pass forwarded** (`sdk-test-final-forwarded.log`).

### In-game legs (slice 14)

Launcher builds forwarded failed exit 7 (remote has no 7ec3f5b Nightly —
the known sync gap); the modded game was built with the pin-built launcher
(`HORIZON_LAUNCHER_OVERRIDE=ports/_shared/bin/launcher-pinbuilt-7ec3f5b/horizon-launcher`,
`launcher-build-pinbuilt-local.log`, exit 0). Legs in
`ports/_shared/evidence/integrateddynamics-menril/` as `e2e-*.log` (copies
as `e2e-menril-*.log` in `evidence/integrateddynamics/`):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-default.log` | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U/U2, V/V2, W/W2, X/X2, Y (chunk held x1 parsed, block placed/read back/broken, `menril_sapling` refused), H–P — same run |
| selftest: `SELFTEST=M` (chunk count demands 2) | `e2e-selftest-m.log` | **FAIL** `Y: held crystalized menril chunks are 1, expected 2` + `EXIT:1` |
| control: same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempts (default, SELFTEST=M, control — each logged) | `e2e-forwarded.log`, `e2e-selftest-m-forwarded.log`, `e2e-control-forwarded.log` | `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |

The first default attempt failed at Y's break (player out of reach of the
block — harness bug, fixed by teleporting adjacent; assertions unchanged);
the fresh default leg above supersedes it.

## Slice 15: the Squeezer minimum (gap 6)

**Chosen from** gap 6, gate-first (logged in
`ports/_shared/evidence/integrateddynamics-squeezer/gate.log`). Upstream at
tag `1.21.1-1.38.2`: menril_log (`BlockMenrilLogConfig:19-28`, rotated
pillar, strength 2.0, wood); squeezer (`BlockSqueezerConfig:17-24` strength
(2.0, 5.0), metal; `BlockEntitySqueezer:48-74` one-slot inventory +
`SingleUseTank(1000)`; ticker squeezes only into an empty tank, pushes
≤100 mB/tick to neighbours); yield 1 log → 1000 mB
`integrateddynamics:menril_resin` (`recipe/squeezer/base/
menril_resin_logs.json`). Pin surfaces (all expressible, precedents cited in
the gate): plain block declaration (slice 14), declared fluid buffer via
`Registrar::block_fluids` + `ModFluidTanks` (the actuallyadditions
collector/placer precedent; contents in the BE `fluids` list), tank-only
fluid declaration via `declare_fluid`, Fluid Reader readback route (slice 6).

### What the slice does

- **`integrateddynamics:menril_log`** — declared plain block with the
  upstream axis property (x/y/z, default y), cube_column model, carried
  log/end textures, self-drop loot. The tree itself stays blocked.
- **`integrateddynamics:squeezer`** — declared block (metal, strength
  2.0/5.0, non-occluding; upstream base + top-1 models carried, single
  state) with a block entity declaring one 1000 mB tank on every face
  (drainable, never filled from outside). Squeezing one log fills it with
  exactly 1000 mB of menril resin (`/integrateddynamics squeeze <pos>`
  operator command, or clicking it with a menril log — the click handler
  mirrors the generator's coal click but is **not game-proven**: aim
  reach measurably desyncs at that script phase, see deviations). A
  facing Fluid Reader reads `amount:1000` exact; `info` names the fluid
  id with the amount. Squeezing into a nonempty tank is refused.
- **Runtime**: `SqueezerTank` (load clamp, one-log squeeze into an empty
  tank only) + capacity/yield/resin constants, unit-tested.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| Item drops in from above, falls through height states 1→7, then squeezes; tank pushes ≤100 mB/tick to neighbours; item outputs from recipes are ejected | squeeze is instant on the command/click into an empty tank; no push, no item outputs, no height animation (single-state block) | the slice 8 generator-fuel precedent (instant fuel action, accumulated buffer); the push/animation are recorded gaps |
| Planks yield 250 mB (`menril_resin_planks.json`) | not carried | planks belong to the blocked tree set |
| O leg right-click placement (slice 2 form) | **operator part-command placement** | harness aim/teleport client-body desync at that script phase (8+ measured attempts local + hosted; isolated probe shows the same forms work standalone): teleports move nobody and aim origin stays frozen at the arena spot. Right-click placement itself remains proven by G/U2/V2/W2/X2 clicks in the same run |

### Coverage (slice 15, gap 6 per part)

| family in the jar | state | where |
|---|---|---|
| `menril_log` block place/readback | **tested** | e2e Z (`menril_log[axis=y]` reads back) |
| squeezer squeeze: 1 log → 1000 mB resin, Fluid Reader exact | **tested (hosted)** | e2e Z (`fluids east=amount:1000`, channel/probe 15; empty differential `amount:0` first; `info` names `integrateddynamics:menril_resin 1000`) — hosted run 49532121290 PASS |
| squeeze refusals (nonempty tank, non-squeezer pos) | **tested (hosted)** | e2e Z (`tank is not empty`, `no Squeezer there`) |
| click-with-log squeeze route | **code-mirrored, not game-proven** | aim reach desync at that phase (see deviations); command route proven |
| neighbour push, item outputs, height animation, mechanical squeezer, GUI | **not ported** | recorded above; GUI is gap 3 |
| slices 1–14 (all legs A–Y incl. O via operator placement) | **tested same run (hosted)** | run 49532121290 PASS + EXIT:0, SELFTEST=1 inverted EXIT:1 |

### Red → green (slice 15, TDD)

1. **Red**: squeeze tests failed forwarded exit 101 (`sdk-test-red-forwarded.log`).
   **Green**: `SqueezerTank` rules — **54 tests pass** (forwarded local
   `sdk-test-final2-forwarded.log` + hosted ladder in run 49532121290).

### In-game legs (slice 15)

Hosted (Tier G primary, acceptance per the 2026-12-15 flip): branch
`test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`, 14c8cd6 + b2ba598), run **49532121290**
PASS (ladder 2m7s + e2e 17m28s, released launcher 0.2.110 native-build
direct). Logs mirrored to `evidence/integrateddynamics/e2e-squeezer-*.log`.
Local legs: Z core assertions passed locally in several runs (resin 1000
exact via Fluid Reader after the `declare_fluid` fix); full local runs
then failed at pre-existing click legs (V2/O aim+teleport desync under
campaign load — see deviations), and local launcher env was removed by the
GH-primary ruling mid-slice. No rendered/vision claim: legs are headless
or offscreen without screenshots.

| Leg | Log | Result |
|---|---|---|
| hosted package leg (run 49532121290) | `e2e-squeezer-default.log` (mirrored `e2e-human.log`) | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U/U2, V/V2, W/W2, X/X2, Y, Z (empty `amount:0`, squeezed `amount:1000` resin exact, refusals), O (operator placement), H–P — same run |
| hosted SELFTEST=1 inverted | `e2e-squeezer-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` |
| hosted ladder | `gh-run-49532121290/ladder-logs-49532121290/` | fmt/test/clippy green, 54 tests, EXIT:0 |
| local Z core (multiple runs) | `e2e-default.log` (final local attempts) | resin `amount:1000` exact + refusals passed; full runs then failed at V2/O click desync (see deviations) |

Build artefacts deleted after recording (owner ruling): local export
cache `~/.cache/horizon-e2e/7ec3f5b/integrateddynamics` (274M) and native
build `native-7ec3f5b-36a834089944` (734M); scratch clone
`/tmp/opencode/id-gh` removed (branch clean: no .jar, only intended port
textures). Remote: no forwarded artefacts this slice (hosted run).

## Slice 16: the Drying Basin minimum (gap 6 closes the menril chain)

**Chosen from** gap 6, gate-first (logged in
`ports/_shared/evidence/integrateddynamics-dryingbasin/gate.log`). Upstream
at tag `1.21.1-1.38.2`: recipe `drying_basin/base/crystalized_menril_block
.json` — 1000 mB menril resin, duration 150 ticks, output one
crystalized_menril_block; BE (`BlockEntityDryingBasin`): SingleUseTank(1000)
drained at completion into the 1-slot output inventory, progress ticking
only while a recipe matches (full tank, empty output). Inverse of the
Squeezer's fill direction (slice 15 declared-tank form, cited in the gate).

### What the slice does

- **`integrateddynamics:drying_basin`** — declared block (strength 2.0/5.0,
  non-occluding; upstream model/texture carried) with a block entity
  declaring one 1000 mB tank (inputs and outputs both reach it) and ticking
  the drying recipe: progress advances per tick with a full resin tank and
  empty output; at 150 ticks the resin drains (tank entry back to empty)
  and one crystalized menril block lands in the output slot (BE data).
- **Runtime**: `DryingBasin` (load clamps resin/progress/output,
  `fill_resin` only into an empty tank, `tick_one` the upstream rule) +
  capacity/duration/yield constants, unit-tested incl. the
  insufficient-resin and occupied-output edges.
- **Harness paths**: `/integrateddynamics dry <pos>` pours one bucket of
  resin into the empty tank (the fuel/squeeze conjure precedent — fluid
  transfer plumbing from a neighbour squeezer is not carried, recorded);
  `info` names fluid id, amount, progress and output item+count. The
  Fluid Reader facing the basin reads the tank exact (1000 drying, 0 drained).

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| Resin arrives by bucket/neighbour handler; output sits in an item-handler slot other machines can take from | resin arrives by the operator dry command; output read back via info (ITEMS slot exposure not declared) | no fluid-transfer/item-handler surface carried this slice; info readout is the slice 8 generator precedent |
| Fire risk at fluid temperature ≥ 573K | not carried | resin is ambient-temperature; no fire state |
| Mechanical drying basin | not carried | gap 6 remainder with the GUI |

### Coverage (slice 16, gap 6 close)

| family in the jar | state | where |
|---|---|---|
| basin recipe: 1000 mB resin → 1 crystalized block over 150 ticks | **tested (hosted)** | e2e AA (progress 88 mid-dry in the hosted log; completion drains to `output integrateddynamics:crystalized_menril_block 1`, tank `amount:0`) |
| basin tank read exact while drying (Fluid Reader) | **tested (hosted)** | e2e AA (`fluids east=amount:1000`, channel/probe 15; empty differential first) |
| dry refusals (non-basin pos) | **tested (hosted)** | e2e AA (`no Drying Basin there`) |
| squeezer squeeze → resin (slice 15) | **tested same run** | e2e Z (1000 mB exact before AA) |
| mechanical drying basin, GUI, fire branch, neighbour fluid transfer | **not ported** | recorded above |
| slices 1–15 (legs A–Z incl. menril block) | **tested same hosted run** | run 49546439670 PASS + EXIT:0, SELFTEST=1 inverted EXIT:1 |

### Red → green (slice 16, TDD)

Tests were written before the implementation; the hosted red dispatch was
blocked by the GitHub API rate limit (recorded in the slice report), and
the first hosted run (49542917746) already carried implementation + tests:
e2e PASS there, ladder red only on fmt (fixed). The green run
**49546439670** is all-green (55 tests hosted).

### In-game legs (slice 16)

Hosted Tier G only (GH-primary; local launcher env removed mid-campaign):
branch `test/github-actions-integrateddynamics`, run **49542917746**
(e2e PASS, ladder fmt red — fixed) then **49546439670** SUCCESS (ladder +
e2e + inverted SELFTEST). Logs mirrored as `e2e-dryingbasin-*.log`;
raw artifacts in `evidence/github-actions-probes/integrateddynamics/`.
No rendered/vision claim (headless/offscreen hosted legs, no screenshots).
Local package archive: none built this slice (hosted-only pipeline;
publisher builds the 0.2.16 archive — the port-root .hmod is still
0.2.15's, `verify-sdk-package` fails only on that stale archive check,
all other checks green). Build artefacts: none created locally this
slice (hosted-only; scratch clones removed by gh-slice.sh).

| Leg | Log | Result |
|---|---|---|
| hosted default (run 49546439670) | `e2e-dryingbasin-default.log` | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U/U2, V/V2, W/W2, X/X2, Y, Z, AA (resin 1000 → drained 0, output crystalized block 1), O (operator placement), H–P — same run |
| hosted SELFTEST=1 inverted | `e2e-dryingbasin-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` |
| hosted ladder (same run) | `github-actions-probes/integrateddynamics/run-49546439670/unit.log` | 55 passed, EXIT:0 |

## Slice 17: the typed-value transformer minimum (gap 8)

**Chosen from** gap 8, gate-first per part (logged in
`ports/_shared/evidence/integrateddynamics-typedvalues/gate.log`):
Portable Logic Programmer GUI entry `blocked(no-screen-surface)` (entry
already landed as the slice 3 variable command); Variable Transformer
Input/Output slot items `blocked(no-part-variable-slot)` (upstream places
them in part variable-slot chains; this port's parts have no slots);
operator application between stored typed values **EXPRESSIBLE** on the
landed Variable Store precedents (slices 3–4 typed BE values + operator
command harness path). Upstream operators cited: `LOGICAL_NOT`
(`Operators.java:140-145`), `ARITHMETIC_INCREMENT`/`DECREMENT`
(`:216-228`), wrong-type `getValue` throws.

### What the slice does

- **`/integrateddynamics transform <src> <dst> <op>`** (operator-only):
  reads the source Variable Store's exact typed value, applies
  `increment`/`decrement` (integer/long, checked) or `not` (boolean) via
  the pure `apply_operator`, and writes the transformed value to the
  destination store, replying with its exact readout. Both ends read back
  quoted in game (`integer:7` → `integer:8`; `boolean:true` →
  `boolean:false`). Wrong-type applications refuse naming the observed
  value (`operator not cannot be applied to integer:7`); unknown
  operators and non-store positions refuse by name.
- **Runtime**: `apply_operator` over the existing `TypedValue`
  (integer/boolean/long), preserving exact type; overflow refuses
  (checked arithmetic — recorded deviation from Java wrap semantics).

### Coverage (slice 17, gap 8 per part)

| family in the jar | state | where |
|---|---|---|
| transformer application increment (integer) | **tested (hosted)** | e2e AB (`integer:7` source → `integer:8` destination, both read back) |
| transformer application not (boolean) | **tested (hosted)** | e2e AB (`boolean:true` → `boolean:false`) |
| transformer wrong-type/unknown-operator refusals | **tested (hosted)** | e2e AB (`cannot be applied to integer:7`, `unknown operator`) |
| transformer decrement/long increment/overflow | **unit-tested** | runtime tests (55→56 hosted ladder) |
| Portable Logic Programmer item + GUI entry | **blocked(no-screen-surface)** | entry already landed as the slice 3 variable command |
| Variable Transformer Input/Output slot items | **blocked(no-part-variable-slot)** | no variable slots in this port's part model |
| string/list/double values, typed network channels, logic programmer GUI | **blocked(typed-value: value-types / no-screen-surface)** | unchanged |
| slices 1–16 (legs A–AA) | **tested same hosted run** | run 49562987180 PASS + EXIT:0 |

### Red → green (slice 17, TDD)

Tests were written before the implementation; the hosted red dispatch was
rate-limit-blocked (prepare pushed, dispatch 403 — recorded). First
green attempt (49557792424) failed only the hosted fmt check (e2e already
PASS); a pos-extraction bug in the transform arm (generic `pos` lookup
ran before dispatch) was found from the hosted log and fixed. Green run
**49562987180** SUCCESS (56 tests).

### In-game legs (slice 17)

Hosted Tier G only: runs 49557792424 (fmt red only) and **49562987180**
SUCCESS (ladder + e2e + inverted SELFTEST) on branch
`test/github-actions-integrateddynamics` @ a8a9d88. Logs mirrored as
`e2e-typedvalues-*.log`. No rendered/vision claim (headless). No local
build artefacts created this slice (hosted-only; gh-slice clones
auto-removed). Local .hmod still 0.2.16's archive (publisher builds
0.2.17's).

| Leg | Log | Result |
|---|---|---|
| hosted default (run 49562987180) | `e2e-typedvalues-default.log` | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U/U2, V/V2, W/W2, X/X2, Y, Z, AA, AB (transform exact both ends + refusals), O (operator placement), H–P — same run |
| hosted SELFTEST=1 inverted | `e2e-typedvalues-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` |

## Slice 18: the Machine Reader role booleans (re-gate)

**Chosen from** slice 17's Next slice, gate-first per boolean (logged in
`ports/_shared/evidence/integrateddynamics-readerbooleans/gate.log`). The
re-gate corrected slice 10's verdict for two booleans: the pin's
transaction abort (`Err` rolls back) is a simulate query, so upstream's
simulate-based `caninsert`/`canextract` (`Aspects.java:618-625`) are
expressible exactly, and `applicable` (`:606-609`, non-null) via capability
presence. `isreceiver`/`isprovider` (`:610-617`) stay
`blocked(no-canReceive-read / no-canExtract-read)`: they are
amount-independent capability flags the pin handler does not expose, and
a probe conflates them with fullness/emptiness.

### What the slice does

- **Three aspects** beside slice 10's booleans: `applicable`, `caninsert`,
  `canextract` (15/0). The glue routes them through simulated probes:
  insert/extract 1 FE inside an aborted transaction, so the reading is
  upstream's simulate semantics with no state change (empty battery:
  applicable 15, caninsert 15, canextract 0; full battery: applicable 15,
  caninsert 0, canextract 15). `energy_role_reading` is the pure rule;
  `machine_reading_at` in support performs the probes for both the
  channel recompute and the `energies` readout.
- **Still refused by name**: `isreceiver`, `isprovider`
  (blocked per above; e2e W refuses `isreceiver`).

### Coverage (slice 18)

| family in the jar | state | where |
|---|---|---|
| `applicable` on empty/full battery | **tested (hosted)** | e2e W (`applicable:15` both states) |
| `caninsert` empty 15 / full 0 (differential pair) | **tested (hosted)** | e2e W (`caninsert:15` empty, `caninsert:0` full) |
| `canextract` empty 0 / full 15 (differential pair) | **tested (hosted)** | e2e W (`canextract:0` empty, `canextract:15` full) |
| `isreceiver` / `isprovider` | **blocked(no-canReceive-read / no-canExtract-read)** | `isreceiver` refused by name in e2e W |
| slices 1–17 (legs A–AB incl. transformer) | **tested same hosted run** | run 49577608599 PASS + EXIT:0 |

### Red → green (slice 18, TDD)

Red hosted run 49568453833 failed the ladder at fmt before the test
compile (e2e already PASS on lib code); the missing-variant compile red
is recorded in the gate log's verdict derivation. Green run
**49577608599** SUCCESS (57 tests; first green attempt 49573117608 passed
e2e and failed only fmt, fixed).

### In-game legs (slice 18)

Hosted Tier G only: runs 49568453833 (red/fmt), 49573117608 (e2e PASS,
fmt red), **49577608599** SUCCESS (`ROUTE_DECISION backend=github
kind=full`). Logs mirrored as `e2e-readerbooleans-*.log`. No screenshots
exported by this harness (headless parsed legs only — stated honestly,
no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default (run 49577608599) | `e2e-readerbooleans-default.log` | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U/U2, V/V2, W/W2 (role booleans exact both states, `isreceiver` refused), X/X2, Y, Z, AA, AB, O (operator placement), H–P — same run |
| hosted SELFTEST=1 inverted | `e2e-readerbooleans-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` |

Build artefacts: none created locally (hosted-only slice).

## Slice 19: the mechanical squeezer and drying basin (gap 6 remainder)

**Chosen from** gap 6's remainder, gate-first (logged in
`ports/_shared/evidence/integrateddynamics-squeezers/gate.log`). Upstream
at tag `1.21.1-1.38.2`: mechanical machines share capacity 100000 FE and
80 FE/tick consumption (`BlockMechanicalSqueezerConfig:15-19`, basin twin);
squeezer recipe log → 1000 mB resin + 2 guaranteed chunks (+2×50% chance),
duration 15; mech basin recipe resin 1000 → block, duration 15 (vs 150
unpowered). Ticker drains energy per working tick, holds progress
unpowered, finalizes at duration (`BlockEntityMechanicalMachine:331-366`).

### What the slice does

- **`integrateddynamics:mechanical_squeezer`** — declared block (metal,
  strength 2.0/5.0; upstream off-model carried, single state) with a
  declared 100000 mB resin tank and a declared 100000 FE energy buffer
  (receive-only: max_insert room-bound, max_extract 0 — upstream's
  canExtract false). `/integrateddynamics power` charges it through the
  ENERGY capability; `mechsqueeze` loads one log; 15 powered ticks at
  80 FE drain the log into 1000 mB resin + 2 guaranteed chunks (chance
  outputs not carried, recorded). Energy after one cycle from a 5000 FE
  charge reads exact 3800.
- **`integrateddynamics:mechanical_drying_basin`** — declared block with
  the same buffer and the slice 16 input tank shape at 1000 mB;
  `mechdry` pours the resin in, 15 powered ticks drain it into one
  crystalized block. Upstream's separate output tank (no fluid output in
  the carried recipe) and lit states are not carried.
- **Runtime**: `MechanicalSqueezer` / `MechanicalDryingBasin` pure rules
  (clamped load, charge room-bound, tick = upstream cadence), unit-tested
  incl. unpowered-hold and full-tank edges. Tick queues mirror the
  generator/basin drains at `level_tick_post`.

### Coverage (slice 19, gap 6 remainder)

| family in the jar | state | where |
|---|---|---|
| mechanical squeezer: charge → squeeze 15 ticks → resin 1000 + 2 chunks, energy 5000→3800 exact | **tested (hosted)** | e2e AC (run 49598941384) |
| mechanical drying basin: charge → dry 15 ticks → block, resin drained, energy 3800 | **tested (hosted)** | e2e AC (same run) |
| mechanical chance outputs (50% chunks), tankOut, lit models, GUI screens | **not ported** | recorded deviations |
| menril tree (sapling/log growth, leaves, wood set) | **blocked(worldgen/tree-growth)** | re-quoted in gate; log block itself carried since slice 15 |
| slices 1–18 (legs A–AB) | **tested same hosted run** | run 49598941384 PASS + EXIT:0 |

### Red → green (slice 19, TDD)

Red hosted run 49568453833 (ladder compile/fmt red on the new tests;
e2e already PASS on lib code). Green attempts: 49573117608 (e2e PASS,
fmt red), 49590885688 (compile red: JavaString keys — fixed), 49591696310
(e2e PASS, fmt red — fixed), **49598941384** SUCCESS (59 tests,
`ROUTE_DECISION backend=github kind=full`).

### In-game legs (slice 19)

Hosted Tier G only: runs above on branch
`test/github-actions-integrateddynamics`. Final run 49598941384 PASS +
EXIT:0, SELFTEST=1 inverted EXIT:1; AC lines quoted in the slice report.
V2 click leg hardened with a 3-attempt loop (intermittent interact
misses under load, slices 15–19 logs). No screenshots exported by this
harness (headless parsed legs only). Package built locally twice
(byte-identical, sha `6fd9ffd5…`, 125373 B, version inside 0.2.19) and
deployed to the port root per the brief's package duty.

| Leg | Log | Result |
|---|---|---|
| hosted default (run 49598941384) | `e2e-squeezers-default.log` | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U/U2, V/V2, W/W2, X/X2, Y, Z, AA, AB, AC (mech squeeze/dry energy exact), O (operator placement), H–P — same run |
| hosted SELFTEST=1 inverted | `e2e-squeezers-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` |

Build artefacts: none created locally this slice beyond the delivered
package (hosted-only pipeline; gh-slice clones auto-removed).

## Slice 20: the menril tree minimum (sapling growth)

**Chosen from** the Next-slice re-gate, gate-first per part (logged in
`ports/_shared/evidence/integrateddynamics-menriltree/gate.log`). Upstream
at tag `1.21.1-1.38.2`: the sapling is a vanilla `SaplingBlock` with a
`TreeGrower` to the `tree_menril` configured feature
(`BlockMenrilSaplingConfig:25-42`, `.randomTicks()`); the feature
(`tree_menril.json`) draws trunk height base 5 + two 0..2 randoms with
3 wider levels, a weighted log provider (10 log : 1 filled log), and a
custom foliage placer (height 5; radius 1/2/2/2/2/1 rows, corners
skipped - `FoliagePlacerMenril:33-47`). The trunk placer refuses the tree
unless grass-or-dirt sits under all four stump sides
(`TrunkPlacerMenril:49-54`).

### Per-part verdicts

| part | verdict | route |
|---|---|---|
| sapling growth | **EXPRESSIBLE - carried** | pin `hook:random_tick` (`BlockPart::random_tick` on `LevelWriteHost`: `set_block`/`set_block_property`, `block_state_id`/`state_property` reads), declaration `random_ticks: true` on the oak-sapling template (stage property from the template); precedents: naturesaura decayed leaves, dynamictrees sapling |
| natural tree generation (worldgen) | **blocked(no-configured-feature-declaration)** | the pin exposes worldgen-context hooks for vanilla features placing blocks, but no declaration surface for configured/placed features or custom placer types; the sapling-grown subset writes the placer shape itself and needs none |

### What the slice does

- **`integrateddynamics:menril_sapling`** — declared block (oak-sapling
  template, random ticks on). Its Part's random tick follows vanilla
  `SaplingBlock` on soil: stage 0 advances to stage 1, stage 1 grows the
  tree; off soil, or without grass-or-dirt under the stump sides, it
  holds. The Part always cancels, so the template's own oak growth never
  runs.
- **`integrateddynamics:menril_leaves`** — declared block (oak-leaves
  template, strength 0.2); leaves decay (`distance`/`persistent`) is not
  carried, so the declaration carries `random_ticks: false` and the
  template's decay never fires. Loot: shears -> leaves, else 5% sapling.
- **Growth**: the minimum tree (height 5 + wider 3 - the bottom of the
  upstream random range, recorded deviation) written port-side exactly
  as the placers shape it: stump cross, base trunk, wider crosses =
  **24 logs**, then six foliage rows (corners and centre skipped, air
  only) = **76 leaves**. The 1/11 filled-log trunk draw, the random
  height, bonemeal forcing, and the rest of the wood set (planks, stairs,
  doors, berries...) are not carried.
- **Runtime**: `sapling_random_tick` / `menril_can_grow` / `menril_tree_at`
  pure rules, unit-tested (stage ladder, soil gates, exact cell counts
  and corner/centre skips).

### Coverage (slice 20)

| family in the jar | state | where |
|---|---|---|
| menril sapling growth: planted `stage=0` -> grown log/leaves readback exact | **tested (hosted)** | e2e AD (run 49632903658: `planted: menril_sapling[stage=0]`, `grown after 1 polls: menril_log[axis=y]`, top/arm/stump logs, leaves, skipped corner air, centre air) |
| ungrown differential: sapling on stone stays a sapling | **tested (hosted)** | e2e AD control cell |
| natural worldgen tree generation | **blocked(no-configured-feature-declaration)** | gate log |
| filled-log draws, random height 5..9, bonemeal, leaves decay, wood set beyond the log, berries | **not ported** | recorded deviations |
| slices 1–19 (legs A–AC) | **tested same hosted run** | run 49632903658 PASS + EXIT:0, SELFTEST=1 inverted EXIT:1 (Y leg now refuses `menril_wood`, the sapling being carried) |

### Red → green (slice 20, TDD)

Red hosted run 49608485436 (fmt red on the new tests). Iterations:
49617850198 (fmt red), 49620881591 (compile red: ambiguous radius -
fixed), 49625406467 (one test expectation wrong - dx=-2 is outside the
radius-1 bottom row - fixed; V2 click flake, attempts raised to 5),
49629890441 (apt 403 infra flake in the install step; ladder green),
49630712484 (e2e Y still refused the now-carried sapling - retargeted to
`menril_wood`), **49632903658 SUCCESS** (61 tests,
`ROUTE_DECISION backend=github kind=full`).

### In-game legs (slice 20)

Hosted Tier G only: runs above on branch
`test/github-actions-integrateddynamics`. Final run 49632903658 PASS +
EXIT:0, SELFTEST=1 inverted EXIT:1. Deterministic growth form: the leg
raises `random_tick_speed` to 4096 and bounded-polls the base cell
(60 polls x 20 ticks = 1200-tick bound; grew on poll 1), restoring 3
afterwards. No screenshots exported by this harness (headless parsed
legs only). Package built locally twice (byte-identical, sha
`db480200…`, 134232 B, version inside 0.2.20) and deployed to the port
root per the brief's package duty.

| Leg | Log | Result |
|---|---|---|
| hosted default (run 49632903658) | `e2e-menriltree-default.log` | **PASS** + `EXIT:0`: A–G, Q/R/S, T, U/U2, V/V2, W/W2, X/X2, Y, Z, AA, AB, AC, AD (sapling grown exact, stone control ungrown), O (operator placement), H–P — same run |
| hosted SELFTEST=1 inverted | `e2e-menriltree-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` |

Build artefacts: none created locally this slice beyond the delivered
package (hosted-only pipeline; gh-slice clones auto-removed).

## Slice 21: the menril wood set beyond the log (woodset10)

**Chosen from** slice 20's Next slice, gate-first per id (logged in
`ports/_shared/evidence/integrateddynamics-woodset10/gate.log`). Jar cites
(blockstates/models/recipes/loot per id in the gate log): all twelve wood
blocks, the berries item (no bush block exists in the jar), and both wall
torches. Pin routes: vanilla-template block declarations
(`minecraft:oak_planks`/`oak_stairs`/`oak_slab`/`oak_door`/`oak_fence`/
`oak_fence_gate`/`stripped_oak_log`/`oak_wood`/`stripped_oak_wood`, the
`deeperdarker`/`occultism` precedents at this pin family), the
`minecraft:torch` template with `light: 14` (the `occultism` spirit_fire
precedent), the filled log as a plain stone-template declaration carrying
`axis`+`facing` enums (the slice 15 menril_log precedent), and the berries
item on the `minecraft:sweet_berries` template (the `rootsclassic`
currant precedent). Natural generation stays
`blocked(no-configured-feature-declaration)`; string/list stay
`blocked(typed-value: value-types)` (short re-quotes in the gate log).

### Per-id verdicts

| id | verdict | where |
|---|---|---|
| `menril_planks`, `menril_planks_stairs`, `menril_slab`, `menril_door`, `menril_fence`, `menril_fence_gate`, `menril_log_stripped`, `menril_wood`, `menril_wood_stripped` | **landed** | oak-template declarations (above), jar models/blockstates/textures carried |
| `menril_log_filled` | **landed** (plain declaration) | stone template + `axis`/`facing` enums, default `axis=y,facing=north` |
| `menril_torch`, `menril_torch_stone` | **landed** | torch template, `light: 14` both |
| `menril_berries` | **landed (item)** | sweet_berries template; no bush block in the jar |
| `menril_torch_wall`, `menril_torch_stone_wall` | **blocked(no-wall-torch-template)** | no port declares a wall-torch template block; refused by name in e2e |
| crystalized slab/stairs/brick families | **not attempted** | out of this slice's wood scope (jar ids recorded in the gate log) |

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| Slab loot drops 2 when `type=double`; door loot only from the lower half; filled log drops itself only under silk touch (else a plain log) | self-drop loot for all twelve | the port's simple self-drop loot precedent; the state-sensitive conditions are recorded, not carried |
| `menril_torch_stone` recipe uses the `c:stones` tag | `minecraft:stone` | the `c:` tag is not carried in this package (the cable recipe's redstone tag is the exception) |
| Filled log is an orientable log whose filled face follows `facing` on the column model | cube model from the stone template with `axis`/`facing` states | plain-declaration route only; the states read back exact |
| Berries are "tasty and illuminating" (light while held upstream) | plain sweet_berries-template item, no held light | no held-light item surface gated this slice |
| Wood recipes craft in a crafting table | recipes land as data (both cycle precedents: slices 14/15); the harness has no crafting-table assertion | recorded since slice 8; the gate's assertion is give/place/readback |
| `menril_logs` tag members join the squeezer/planks inputs | tag files carried verbatim (block + item) | the planks recipe keys on `#integrateddynamics:menril_logs` |

### Coverage (slice 21)

| family in the jar | state | where |
|---|---|---|
| twelve wood blocks place/readback exact (id exact, state quoted) | **tested (hosted)** | e2e AE (run 49648840288): planks bare; stairs `[facing=north,half=bottom,shape=straight,waterlogged=false]`; slab `[type=bottom,waterlogged=false]`; door `[facing=north,half=lower,hinge=left,open=false,powered=false]`; fence `[east=false,north=false,south=false,waterlogged=false,west=false]`; fence gate `[facing=north,in_wall=false,open=false,powered=false]`; stripped/wood/wood-stripped `[axis=y]`; filled `[axis=y,facing=north]`; both torches bare |
| `menril_berries` item given/held | **tested (hosted)** | e2e AE (`held menril berries: 1` parsed from inventory) |
| undeclared id refused | **tested (hosted)** | e2e AE (`Unknown block type 'integrateddynamics:menril_planks_slab'`); Y leg now refuses `menril_torch_wall` (blocked wall torch) |
| wood recipes + `menril_logs` tags | **declared, not crafted in game** | recipe/tag files in the package (zip-listed in the slice report); slice 14 precedent |
| wall torches | **blocked(no-wall-torch-template)** | gate log; Y refusal above |
| crystalized slab/stairs/brick variants | **not attempted** | next slice candidate (plain declarations, same routes) |
| natural tree generation; string/list typed values | **blocked(no-configured-feature-declaration) / blocked(typed-value: value-types)** | short re-quotes in the gate log |
| slices 1–20 (legs A–AD incl. menril tree growth) | **tested same hosted run** | run 49648840288 PASS + EXIT:0, SELFTEST=1 inverted EXIT:1 (growth kept deterministic: `random_tick_speed 4096` bounded poll, AD leg) |

### Red → green (slice 21, TDD)

Red hosted run **49642562551** (ladder failure; e2e green on the old bytes):
the new tests were pushed before the implementation and the ladder stopped
at fmt (`red-fmt.log` in the woodset10 evidence) - the slices 16/18/20
pattern; the compile-red (missing `MENRIL_WOODSET_BLOCKS` /
`menril_woodset_block` / `menril_torch_light`) is derived from the pushed
diff. Green attempt 49646560738 failed on two fmt spots in the new runtime
code and the fence state-string order in AE (assertions unchanged, fence
substring corrected to the observed `[east=false,...`); **49648840288
SUCCESS** (64 tests, `ROUTE_DECISION backend=github kind=full`).

### In-game legs (slice 21)

Hosted Tier G only: runs above on branch
`test/github-actions-integrateddynamics`. Final run 49648840288 PASS +
EXIT:0, SELFTEST=1 inverted EXIT:1 naming the observed H value. No
screenshots exported by this harness (mirror: `no e2e-shots artifact`;
headless parsed legs only, no visual claim). Package built locally twice
(byte-identical, sha `3d1b1ecd…`, 169648 B, version inside 0.2.21) and
deployed to the port root per the brief's package duty. Merge state at
slice time: main head 0.2.19, PR #2383 OPEN (`Update integrateddynamics
0.2.20`, checked via `gh pr view`); 0.2.21 verified unused on main - the
publisher appends it to the retained PR, never a duplicate.

| Leg | Log | Result |
|---|---|---|
| hosted default (run 49648840288) | `e2e-woodset10-default.log` | **PASS** + `EXIT:0`: A–AD plus AE (twelve wood blocks exact, berries held 1, invented id refused) — same run |
| hosted SELFTEST=1 inverted | `e2e-woodset10-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` (`SELFTEST=U` inverts AE's first cell the same way) |
| hosted ladder (same run) | `github-actions-probes/integrateddynamics/run-49648840288/unit.log` | 64 passed, EXIT:0 |

Build artefacts deleted after recording: local package-build copies under
`target/horizon-mod/` and the scratch `/tmp/opencode/id-pkg1.hmod` (the
deployed port-root `.hmod` is the deliverable and stays); no export cache
or native builds were created locally (hosted-only pipeline; gh-slice
clones auto-removed).

## Slice 22: the crystalized menril variants

**Chosen from** slice 21's Next slice, gate-first per part (the row is quoted
verbatim in `ports/_shared/evidence/integrateddynamics-crystalized/gate.log`):
the **crystalized menril slab/stairs/brick/brick-slab/brick-stairs** beside the
`crystalized_menril_block` carried since slice 14. Jar at tag `1.21.1-1.38.2`:
each of the five ids ships blockstate(s), block and item models, a loot table,
lang and recipes; the brick carries its own
`textures/block/crystalized_menril_brick.png`. Pin routes, all already proven
in this port: `minecraft:oak_slab` and `minecraft:oak_stairs` by
`menril_slab`/`menril_planks_stairs` (slice 21), `minecraft:stone` by
`crystalized_menril_block` (slice 14). No recut: the manifest already named
`7ec3f5b` (re-measured at the gate), so no pin flip happened in this slice; the
version bump is this slice's product.

### What the slice does

- **Five declared blocks**: `crystalized_menril_block_slab` and
  `crystalized_menril_brick_slab` on the oak-slab template,
  `crystalized_menril_block_stairs` and `crystalized_menril_brick_stairs` on
  the oak-stairs template, and `crystalized_menril_brick` as a plain cube on
  the stone template. Their properties mirror the carried parent block's
  declaration (`hardness`/`explosion_resistance` 1.5, no tool required,
  `minecraft:snow_block` sounds) - the same upstream material family; the
  vanilla template supplies only the state shape.
- **Carried jar assets**: the five blockstates, the eleven block models
  (slab/top, stairs/inner/outer for both families, the brick cube), the five
  item models and the brick texture. Parents are namespaced `minecraft:` like
  the earlier carried models.
- **Self-drop loot tables** for all five, in the 26.3 singular-`condition`
  shape (the slice 14/21 precedent), each with its own `random_sequence`.
- **Crafting recipes** carried as data in the 26.3 dialect (brick 2x2 from the
  block -> 4, both slabs from their block -> 6, both stairs -> 4). The jar's
  seven stonecutting recipes are **not carried**: this port has no
  stonecutting recipe precedent and no in-game crafting assertion to prove
  one; the crafting recipes already produce every output.
- **Runtime**: `CRYSTALIZED_MENRIL_VARIANTS` (the five ids) and
  `crystalized_menril_variant(id)`, unit-tested; the parent block, the
  uncarried chorus family and unknown ids are refused.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| Slab loot drops 2 when `type=double` | self-drop 1 for every state | the port's simple self-drop loot precedent (slice 21); the state-sensitive condition is recorded, not carried |
| Seven stonecutting recipes (block/brick -> slab/stairs/brick) | not carried | no stonecutting recipe precedent in this port and no in-game crafting assertion; the crafting recipes give the same outputs |
| Each class has its own block config (strength/sound) | the five mirror the parent block's declaration | the per-class constants are not readable from the jar without decompiling; the parent's upstream-read values are the closest evidence |
| Recipes craft in a crafting table | recipes land as data (package-inspected) | the harness has no crafting-table assertion surface (recorded since slice 8; slices 14/15/21 precedent) |
| The jar also ships `crystalized_chorus_*` block/brick/slab/stairs | not attempted | the chorus family is not carried anywhere in this port and is outside the Next-slice row |

### Upstream defects fixed

- The jar's two stairs **item** models (`crystalized_menril_block_stairs.json`,
  `crystalized_menril_brick_stairs.json`) end with a stray `s` after the JSON
  object (`}\ns`) - invalid JSON extra data. The port carries the clean
  parent object. A user would notice it only as a missing/failed item model
  where the parser is strict; worth an upstream report only if asked.

### Coverage (slice 22)

| family in the jar | state | where |
|---|---|---|
| `crystalized_menril_block_slab` place/readback exact | **tested (hosted)** | e2e AF (run 49773512043): `[type=bottom,waterlogged=false]` |
| `crystalized_menril_block_stairs` place/readback exact | **tested (hosted)** | e2e AF: `[facing=north,half=bottom,shape=straight,waterlogged=false]` |
| `crystalized_menril_brick` place/readback exact | **tested (hosted)** | e2e AF: bare id |
| `crystalized_menril_brick_slab` place/readback exact | **tested (hosted)** | e2e AF: `[type=bottom,waterlogged=false]` |
| `crystalized_menril_brick_stairs` place/readback exact | **tested (hosted)** | e2e AF: `[facing=north,half=bottom,shape=straight,waterlogged=false]` |
| crafting recipes for the five | **declared, not crafted in game** | recipe files in the package; no crafting-table surface (see deviations) |
| stonecutting recipes | **not carried** | see deviations |
| slab double-drop loot | **not carried** | self-drop deviation above |
| chorus variants | **not attempted** | out of scope |
| slices 1–21 (legs A–AE) | **tested same hosted run** | run 49773512043 PASS + `EXIT:0`, SELFTEST=1 inverted `EXIT:1` |

### Red → green (slice 22, TDD)

1. **Red** hosted run **49770257588** (tests pushed first, implementation
   absent; baseline intact: slice 21's 64 tests): `unit.log` - `E0425` x6,
   `cannot find function crystalized_menril_variant in this scope` (and the
   constant), `EXIT:101`; `e2e-human.log` -
   `FAIL: AF (integrateddynamics:crystalized_menril_block_slab): the cell
   reads minecraft:air, expected integrateddynamics:crystalized_menril_block_slab`
   + `EXIT:1`.
2. **Green** hosted run **49773512043** SUCCESS: **66 tests** (64 + 2),
   `fmt`/`clippy`/`unit` all `EXIT:0`, the AF readback lines in the e2e log,
   and the inverted SELFTEST leg `FAIL: H: the cable's value is 15, expected
   14` + `EXIT:1`. `ROUTE_DECISION backend=github kind=full` (Circle token
   suspended -> GH, the probe's own rationale).

### In-game legs (slice 22)

Hosted Tier G only: branch `test/github-actions-integrateddynamics` @
b8f24a1, run **49773512043** SUCCESS (both jobs: `ladder (fmt/test/clippy)`
and `e2e (install/prepare/native-build + tools/e2e.sh)`). No screenshots
exported by this harness (`no e2e-shots artifact`; headless parsed legs only,
no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default | `e2e-human.log` (mirrored in `github-actions-probes/integrateddynamics/run-49773512043/`) | **PASS** + `EXIT:0`: A–AE, AF (five variants read back exact), O (operator placement), H–P - same run |
| hosted SELFTEST=1 inverted | `e2e-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` (`SELFTEST=Y` inverts AF's first cell the same way: it demands the parent block and the cell reads the slab) |
| hosted ladder | `fmt.log`, `unit.log`, `clippy.log`, `native-build.log` | fmt `EXIT:0`, 66 passed, clippy `EXIT:0`, native build `EXIT:0` (`native-7ec3f5b-405c6693125b`) |
| package check / fits / verify (local, package duty) | `cargo horizon-mod check`, `fits --build 7ec3f5b`, `verify-sdk-package.py` | check `integrateddynamics 0.2.22 ... 184263 bytes`, fits `7ec3f5b  made for`, verify `1/1 package(s) verified` |

Build artefacts: two package-build copies under `target/horizon-mod/` and
`/tmp/opencode/id-pkg1-0.2.22.hmod` deleted after recording (the deployed
port-root `.hmod` is the deliverable and stays); no export cache or native
builds created locally (hosted-only pipeline; gh-slice clones auto-removed).

## Slice 23: the crystalized chorus variants

**Chosen from** slice 22's Next slice, gate-first (logged in
`ports/_shared/evidence/integrateddynamics-chorus/gate.log`). Jar census:
6 blockstates, 12 block models, 7 item models (six blocks + the chunk), 6 loot
tables, 7 crafting recipes and 3 textures for `crystalized_chorus_block`,
`_brick`, `_block_slab`, `_brick_slab`, `_block_stairs`, `_brick_stairs` and the
`crystalized_chorus_chunk` item. Every part is EXPRESSIBLE on a template route
already proven in this port: `minecraft:stone` cubes (crystalized menril block,
slice 14), `minecraft:oak_slab` (slice 22), `minecraft:oak_stairs` (slice 22),
`minecraft:paper` item (the menril chunk). No recut: the manifest already
named `7ec3f5b` at the gate; the version bump is this slice's product.

### What the slice does

- **Six declared blocks**: `crystalized_chorus_block` and `_brick` as plain
  cubes on the stone template, `_block_slab`/`_brick_slab` on the oak-slab
  template and `_block_stairs`/`_brick_stairs` on the oak-stairs template.
  Their properties mirror the carried crystalized menril family declaration
  (`hardness`/`explosion_resistance` 1.5, no tool required,
  `minecraft:snow_block` sounds) - the per-class upstream constants are not
  readable from the jar without decompiling, so the same-material-family
  declaration is the closest evidence (deviation below).
- **`crystalized_chorus_chunk` item** (`minecraft:paper` template, the menril
  chunk precedent) with its 26.3 item model definition and carried texture.
- **Carried jar assets**: the six blockstates, the twelve block models
  (cube x2, slab/slab_top x4, stairs/inner/outer x6, vanilla parents
  namespaced `minecraft:`), the seven item models (the chunk adapted from the
  jar's CyclopsCore flat parent to vanilla `minecraft:item/generated`), and the
  three textures (chorus block, chorus brick, chorus chunk).
- **Self-drop loot tables** for all six, in the 26.3 singular-`condition` shape
  (the slice 14/22 precedent), each with its own `random_sequence`.
- **Seven crafting recipes** in the 26.3 dialect: block from 9 chunks, chunk
  from the block -> 9, brick 2x2 from the block -> 4, both slabs from their
  block -> 6, both stairs from their block -> 4. The jar's
  squeezer/drying-basin chorus recipes are **not carried**: they need the
  `liquid_chorus` fluid (`blocked(no-chorus-fluid)`), a later family.
- **Lang** entries for the six blocks and the chunk (upstream names), and the
  chorus block + chunk added to the creative tab.
- **Runtime**: `CRYSTALIZED_CHORUS_VARIANTS` (the six ids) and
  `crystalized_chorus_variant(id)`, unit-tested; the menril family, the
  template ids and unknown ids are refused, and the two families never accept
  each other's ids. The slice-22 menril doc comments now point at the chorus
  table instead of calling the family uncarried.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| Slab loot drops 2 when `type=double` | self-drop 1 for every state | the port's simple self-drop loot precedent (slice 21/22); the state-sensitive condition is recorded, not carried |
| Each class has its own block config (strength/sound) | the six mirror the carried crystalized menril family declaration | per-class constants are not readable from the jar without decompiling; the same-material-family values are the closest carried evidence |
| Recipes craft in a crafting table | recipes land as data (package-inspected) | the harness has no crafting-table assertion surface (recorded since slice 8; slices 14/15/21/22 precedent) |
| Squeezer/basin produce the block from `liquid_chorus` (125 mB per popped chorus fruit or proto chorus; 1000 mB + 300 ticks -> block) | not carried | the `liquid_chorus` fluid, proto chorus item and bucket are a separate family (`blocked(no-chorus-fluid)`); the crafting recipes produce every carried item |

### Upstream defects fixed

- The jar's `crystalized_chorus_brick_stairs.json` **item** model ends with a
  stray `s` after the JSON object (the same defect slice 22 fixed for the two
  menril stairs item models). The port writes the clean parent object. A user
  would notice it only as a missing/failed item model where the parser is
  strict; worth an upstream report only if asked.

### Coverage (slice 23)

| family in the jar | state | where |
|---|---|---|
| `crystalized_chorus_block_slab` place/readback exact | **tested (hosted)** | e2e AG (run dc8692f1): `[type=bottom,waterlogged=false]` |
| `crystalized_chorus_block_stairs` place/readback exact | **tested (hosted)** | e2e AG: `[facing=north,half=bottom,shape=straight,waterlogged=false]` |
| `crystalized_chorus_brick` place/readback exact | **tested (hosted)** | e2e AG: bare id |
| `crystalized_chorus_brick_slab` place/readback exact | **tested (hosted)** | e2e AG: `[type=bottom,waterlogged=false]` |
| `crystalized_chorus_brick_stairs` place/readback exact | **tested (hosted)** | e2e AG: `[facing=north,half=bottom,shape=straight,waterlogged=false]` |
| `crystalized_chorus_block` place/readback exact | **tested (hosted)** | e2e AG: bare id |
| `crystalized_chorus_chunk` item give + inventory | **tested (hosted)** | e2e AG: given x1, parsed `held crystalized chorus chunks: 1` |
| an invented chorus id refused | **tested (hosted)** | e2e AG: `Unknown block type 'integrateddynamics:crystalized_chorus_brick_wall'` |
| crafting recipes for the seven | **declared, not crafted in game** | recipe files in the package; no crafting-table surface (see deviations) |
| slab double-drop loot | **not carried** | self-drop deviation above |
| squeezer/basin chorus recipes, proto chorus, bucket | **blocked(no-chorus-fluid)** | needs the `liquid_chorus` fluid family; not attempted |
| slices 1–22 (legs A–AF) | **tested same hosted run** | run dc8692f1 PASS + `EXIT:0`, SELFTEST=1 inverted `EXIT:1` |

### Red → green (slice 23, TDD)

1. **Red** hosted run **a881f8e2-4308-468b-bfb2-dc87d05fd85b** (CircleCI pipeline 6,
   `ROUTE_DECISION backend=circle kind=full`; tests + harness pushed first,
   implementation absent; baseline intact: slice 22's 66 tests):
   `unit.log` - `E0425` x6, `cannot find value CRYSTALIZED_CHORUS_VARIANTS` /
   `cannot find function crystalized_chorus_variant`, `EXIT:101`;
   `e2e-human.log` - `FAIL: AG (integrateddynamics:crystalized_chorus_block_slab):
   the cell reads minecraft:air, expected integrateddynamics:crystalized_chorus_block_slab`
   + `EXIT:1`.
2. **Green** hosted run **dc8692f1-5a00-4aa7-9fea-1af78cc4cf34** (CircleCI
   pipeline 8, `ROUTE_DECISION backend=circle kind=full`) success:
   **68 tests** (66 + 2), `fmt`/`clippy`/`unit` all `EXIT:0`, the six AG
   readback lines in the e2e log, and the inverted SELFTEST leg
   `FAIL: H: the cable's value is 15, expected 14` + `EXIT:1`.

### In-game legs (slice 23)

Hosted Tier G: branch `test/github-actions-integrateddynamics` @ `2417464`.
No screenshots exported by this harness (headless parsed legs only, no visual
claim).

| Leg | Log | Result |
|---|---|---|
| hosted default | `e2e-chorus-default.log` (mirrored `github-actions-probes/integrateddynamics/run-dc8692f1-…/e2e-human.log`) | **PASS** + `EXIT:0`: A–AE, AF (menril variants), AG (six chorus readbacks exact, chunk held 1x, invented id refused), O, H–P - same run |
| hosted SELFTEST=1 inverted | `e2e-chorus-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` |
| hosted ladder | `unit-chorus-run.log`, `sdk-clippy-chorus.log`, `fmt` in the run dir | fmt `EXIT:0`, 68 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package check / fits / verify (local, package duty) | `sdk-check-chorus.log`, `sdk-fits-chorus.log`, `verify-sdk-package.py` | check `integrateddynamics 0.2.23 … 203167 bytes`, fits `7ec3f5b  made for`, verify `1/1 package(s) verified` |
| SELFTEST=Z (chorus first cell demands the parent) | written in the harness, **not separately hosted** | the branch attempt 49855098497 (GH, `ROUTE_DECISION backend=github kind=full`) failed earlier at the pre-existing V2 click/aim flake (the identical port bytes passed V2 on Circle in dc8692f1) before reaching AG; the RED run already proved the AG assertion fails naming the observed state |

The GH attempt `49855098497` is kept in its probes dir as the record of the
aim-flake failure (V2 right-click placement), not a product verdict: the same
port bytes passed the same leg on CircleCI.

Visual: headless (the harness launches the game with --headless and takes no screenshots), no frames, no visual claim

## Slice 24: the liquid chorus chain

**Chosen from** slice 23's Next slice, gate-first (logged in
`ports/_shared/evidence/integrateddynamics-liquidchorus/gate.log`). Jar census
(data files only, `unzip -p`): 2 base squeezer recipes (`125` mB
`integrateddynamics:liquid_chorus` from `minecraft:popped_chorus_fruit` and
from `integrateddynamics:proto_chorus`), 1 base drying-basin recipe (`1000` mB
of `liquid_chorus` over `duration: 300` -> `integrateddynamics:crystalized_chorus_block`),
3 mechanical variants (2 mechanical squeezer + 1 mechanical drying basin,
recorded not ported), the `proto_chorus` crafting recipe, and the
`proto_chorus` / `bucket_liquid_chorus` item models and textures. The
`block_liquid_chorus` fluid block is not carried (no fluid block for
`menril_resin` either - recorded). No recut: the manifest already named
`7ec3f5b`; the version bump is this slice's product.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### What the slice does

- **`liquid_chorus` fluid declared** beside `menril_resin`
  (`r.declare_fluid("liquid_chorus")`, `src/lib.rs`): the pin resolves the id
  its tank handler reads by.
- **`ProcessFluid` enum** (`Empty` / `MenrilResin` / `LiquidChorus`) with
  `from_id` / `id`, replacing the resin-only tank identity: the Squeezer's and
  the Drying Basin's tanks now save and restore a fluid identity beside their
  amount, and the readouts name it.
- **Squeezer recipes as pure data**: `squeeze_recipe(item)` - menril log ->
  1000 mB `menril_resin` (unchanged), popped chorus fruit or proto chorus ->
  125 mB `liquid_chorus` (`CHORUS_MB_PER_SQUEEZE`). `SqueezerTank::squeeze_item`
  fills only an empty tank, refusing a second squeeze unchanged.
- **Drying Basin recipes as pure data**: `drying_recipe(fluid)` - menril resin
  -> 1000 mB over 150 ticks into a crystalized menril block (unchanged),
  liquid chorus -> 1000 mB over 300 ticks into a crystalized chorus block
  (`CHORUS_MB_PER_CRYSTALIZED_BLOCK`, `CRYSTALIZED_CHORUS_DRY_TICKS`). The
  output slot carries the item id, and a drained basin whose saved output names
  a recipe's item recovers that recipe's fluid on load.
- **`proto_chorus` and `bucket_liquid_chorus` item declarations** (paper and
  bucket templates) with their 26.3 item definitions, models and carried
  textures; the `proto_chorus` crafting recipe (shapeless: 2 menril berries +
  2 `#c:ender_pearls`) in the 26.3 dialect.
- **`/integrateddynamics squeeze <pos> [item]` and `dry <pos> [fluid]`**: the
  optional argument selects the chorus chain (`popped_chorus_fruit`,
  `proto_chorus`, `liquid_chorus`), defaults are the menril resin path, and an
  unknown name is refused by name.
- **e2e phase AH**: an empty Squeezer facing a Fluid Reader reads amount 0 (the
  differential); one popped chorus fruit fills it with exactly 125 mB
  (`fluids east=amount:125`, channel/probe 15) and a second squeeze is refused;
  a proto chorus yields the same 125; an unknown item is refused; a Drying
  Basin filled with 1000 mB reads exact, dries over 300 ticks into one
  `integrateddynamics:crystalized_chorus_block` and drains to 0; the
  `proto_chorus` and `bucket_liquid_chorus` items are held x1.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| Mechanical Squeezer/Basin also run the chorus recipes | the mechanical machines stay menril-only | their chorus variants are a separate family (mechanical machines generalized), recorded not ported in the gate census |
| A `block_liquid_chorus` fluid block ships | not carried | no fluid block exists for `menril_resin` either; the fluid is declared by id |
| `bucket_liquid_chorus` places and picks up the fluid | a plain carried item | the port has no bucket/fluid-interaction part; the tank is filled by the harness command or neighbour handler |
| The proto chorus recipe needs 2 ender pearls | carried as `#c:ender_pearls` (the convention tag) | the port's 26.3 dialect recipe shape; no crafting-table assertion surface (as every carried recipe since slice 8) |

### Coverage (slice 24)

| family in the jar | state | where |
|---|---|---|
| `liquid_chorus` declared and read back through a tank | **tested (hosted)** | e2e AH (run 49889667093): `fluids east=amount:125` after one popped chorus fruit |
| squeezer 125 mB from popped chorus fruit | **tested (hosted)** | e2e AH: `Squeezer at 231,101,-14: integrateddynamics:liquid_chorus 125` |
| squeezer 125 mB from proto chorus | **tested (hosted)** | e2e AH: `Squeezer at 239,101,-14: integrateddynamics:liquid_chorus 125` |
| a second squeeze refused / unknown item refused | **tested (hosted)** | e2e AH: `this Squeezer's tank is not empty`, `unknown squeeze item: not_a_fruit` |
| drying basin 1000 mB fill + 300 ticks -> chorus block | **tested (hosted)** | e2e AH: `progress 88` mid-dry, then `liquid_chorus 0 progress 0 output integrateddynamics:crystalized_chorus_block 1`, tank drained to 0 |
| `proto_chorus` / `bucket_liquid_chorus` items | **tested (hosted)** | e2e AH: `held proto chorus: 1`, `held liquid chorus buckets: 1` |
| `proto_chorus` crafting recipe | **declared, not crafted in game** | recipe file in the package; no crafting-table surface |
| mechanical squeezer/basin chorus recipes | **not ported** | mechanical machines stay menril-only (gate census 3) |
| `block_liquid_chorus` fluid block, bucket fluid interaction | **not carried** | deviations above |

### Red -> green (slice 24, TDD)

1. **Red** hosted run **49874464975** (`ROUTE_DECISION backend=github kind=full`;
   the Circle token probe failed so the route was GitHub):
   `e2e-human.log` - `Incorrect argument for command` on the old
   `squeeze <pos>` spec, then
   `FAIL: AH: the chorus squeeze reply does not name liquid_chorus: no reply`
   + `EXIT:1`. The runtime family compiled in that push, so the red is the
   in-game assertion failing by name, the fail-capable evidence the parity rule
   requires.
2. **Green attempt 1** run **49878325527**: compile errors in `src/support.rs`
   (`E0308` `&JavaString` where `&str` was expected; `E0599` `is_empty`/`as_str`
   on `&JavaString`), `unit.log` `EXIT:101` - a build failure, not a product
   verdict.
3. **Green attempt 2** run **49880013508**: `E0599` `into_owned` on `String`,
   `EXIT:101`.
4. **Green attempt 3** run **49886866711**: `unit.log` `EXIT:0` (72 tests),
   `clippy.log` `question_mark` `EXIT:101`; the e2e leg failed at the
   pre-existing V2 fluid-reader click/aim flake (`FAIL: the right click did not
   place the fluid reader on the west face`) before reaching AH, `EXIT:1`.
5. **Green** hosted run **49889667093** (`ROUTE_DECISION backend=github kind=full`,
   branch @ `3cd7391`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), **72 tests
   passed** (68 + 4 new), native build `EXIT:0`; e2e default **PASS** +
   `EXIT:0` with phase AH's exact readbacks; inverted SELFTEST leg
   `FAIL: H: the cable's value is 15, expected 14` + `EXIT:1`.
6. **SELFTEST=AA** hosted run **49899431282** (branch @ `c771722`, the branch
   workflow's inverted leg set to `SELFTEST=AA` for this one run):
   `e2e-selftest.log` - `FAIL: AH (squeezed chorus): the tank holds 125 mB,
   expected 126` + `EXIT:1`; the default leg in the same run was PASS +
   `EXIT:0`.

### In-game legs (slice 24)

Hosted Tier G: branch `test/github-actions-integrateddynamics` @ `3cd7391`
(GitHub Actions run 49889667093). No screenshots exported by this harness
(headless parsed legs only, no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default | `github-actions-probes/integrateddynamics/run-49889667093/e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AH (125 mB exact x2, refusals, 1000 mB -> chorus block, items held x1) |
| hosted SELFTEST=1 inverted | `run-49889667093/e2e-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` |
| hosted SELFTEST=AA inverted (chorus amount) | `run-49899431282/e2e-selftest.log` | **FAIL** `AH (squeezed chorus): the tank holds 125 mB, expected 126` + `EXIT:1` |
| hosted ladder | `run-49889667093/{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 72 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package check / fits / verify (local, package duty) | `sdk-check-liquidchorus.log`, `sdk-fits-liquidchorus.log`, `verify-sdk-package.py` | check `integrateddynamics 0.2.24 … 210368 bytes`, fits `7ec3f5b  made for`, verify `1/1 package(s) verified` |

Visual: headless (the harness launches the game with --headless and takes no screenshots), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

## Slice 25: the string typed value

**Chosen from** gap 1's remainder (`blocked(typed-value: value-types)` for string/list), gate-first
(logged in `ports/_shared/evidence/integrateddynamics-stringvalue/gate.log`). Upstream at tag
`1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, clone at
`ports/_shared/upstream/integrateddynamics`): `ValueTypeString.java:26` names the type `string`,
`:29-31` its default is `""`, `:44-52` it serializes to a `StringTag` and deserializes any tag via
`getAsString()`, `:60-62` `parseString` accepts any text unchanged, and `:70-87` `ValueString` holds
a plain `String` compared by its text. Upstream has no string-to-redstone writer aspect
(`AspectWriteBuilders.java:262-265` covers boolean and integer only), so a string's channel
contribution is 0. The `7ec3f5b` SDK has no typed-value or variable-store surface (five grep
patterns over `api-source/crates` empty; `surface.json` none) - the slice is port-owned logic on the
surfaces slices 3/4 proved: `runtime::TypedValue`, `support::typed_at`/`set_typed_value`, the
`variable` command and the cable channel recompute. The jar census (`unzip -l`): the value type's
programmer-screen icon model, its aspect models/textures and the lang key
`"valuetype.integrateddynamics.string": "String"`; no data file declares a string variable.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### What the slice does

- **`TypedValue::String(String)`** - a fourth variant beside `Integer`/`Boolean`/`Long`:
  `parse("string", raw)` accepts any text unchanged (`parseString`), `type_name` is `string`,
  `exact_string` is `string:<text>` (an empty string reads `string:`), and `redstone_level` is 0
  (no upstream string redstone conversion). `TypedValue` is no longer `Copy`: `exact_string`,
  `redstone_level`, `type_name` and `apply_operator` take `&self`/`&TypedValue` because they only
  read, and the call sites that reused a moved value were split.
- **Store** - `var_kind=string` with the payload in `var_string` as a `Tag::String`;
  `/integrateddynamics variable <pos> string <text>` (operator-only) writes it and
  `/integrateddynamics info <pos>` reads it back exact. The type gate now lists
  `integer|boolean|long|string`; `list` is the refused-by-name example.
- **Through the cable network** - a touching store's string contributes redstone level 0 to the
  one strongest-reading channel, so an adjacent writer emits 0 and a probe reads 0 while the store
  keeps `string:hello` exact.
- **`TypedValue` operators** - a string carries none (`not`/`increment` refuse), unit-tested.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| A string's value is a typed value on the network's variable system | the exact text is the store's `info` readout; the channel carries 0 | this port has one integer channel per network (slice 1); a string has no redstone conversion upstream either |
| The value type is chosen in the logic programmer with a card | the operator `variable` command writes it (slice 2's `aspect` precedent) | the logic programmer screen is gap 3 |
| Any NBT tag deserializes via `getAsString()` | only a saved `Tag::String` under `var_kind=string` reads back | the store writes what it reads; other tags are not produced by this slice |

### Coverage (slice 25)

| family in the jar | state | where |
|---|---|---|
| string typed value exact (`string:hello`, `string:`, `string:42`) | **tested** | unit (`a_typed_string_keeps_its_exact_value`); e2e AI `Variable Store at 206,101,6: variable string:hello` |
| string channel contribution 0 | **tested** | e2e AI: integer differential channel 7 first, then channel 0 inactive, probe 0, lamp dark after the string |
| a string operator refused | **tested** | unit (`apply_operator` on a string) |
| type refusal (`list`) and value refusal (long overflow) leave the stored string | **tested** | e2e AI (`unknown variable type`, `invalid long variable value`, then `string:hello` re-read) |
| SELFTEST inversion names the observed value | **tested** | run 49933814186: `FAIL: AI (string exact): the stored variable is string:hello, expected string:hellp` + `EXIT:1` |
| `list`, double, NBT, operators, stacks | **blocked(typed-value: value-types)** | `list` refused by name in e2e S and AI; unchanged |

### Red → green (slice 25, TDD)

1. **Red** hosted run **49916373581** (`ROUTE_DECISION backend=github kind=full`; branch
   `test/github-actions-integrateddynamics` @ `d6d0f4b`): `unit.log` -
   `error[E0599]: no variant, associated function, or constant named 'String' found for enum
   'runtime::TypedValue' in the current scope`, `EXIT:101`; `e2e-human.log` -
   `FAIL: AI (string exact): the stored variable is integer:7, expected string:hello` + `EXIT:1`.
2. **Green attempt 1** run **49923298761** (`d922b34`): `unit.log` - `E0308` at
   `value.clamp(0, 15)` (`expected &i64, found integer`: `Ord::clamp` resolved on `&i64`) and
   `E0606` casting `&i64` to `u8`, `EXIT:101` - a compile failure, not a product verdict; fixed
   with an explicit dereference.
3. **Green** hosted run **49926497403** (`d46de9e`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings),
   **74 tests passed** (72 + 2), native build `EXIT:0`; e2e default **PASS** + `EXIT:0`; inverted
   `SELFTEST=1` leg `FAIL: H: the cable's value is 15, expected 14` + `EXIT:1`.
4. **SELFTEST=AB** hosted run **49933814186** (`5544b71`, the final bytes incl. the PASS summary
   line; the branch workflow's inverted leg set to `SELFTEST=AB` for this one run): default leg
   **PASS** + `EXIT:0`; inverted leg `FAIL: AI (string exact): the stored variable is
   string:hello, expected string:hellp` + `EXIT:1`.

### In-game legs (slice 25)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`). No screenshots exported by this harness (headless
parsed legs only, no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default | `github-actions-probes/integrateddynamics/run-49933814186/e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AI (string exact, channel/probe 0, refusals leave it unchanged) |
| hosted SELFTEST=AB inverted | `run-49933814186/e2e-selftest.log` | **FAIL** `AI (string exact): the stored variable is string:hello, expected string:hellp` + `EXIT:1` |
| hosted SELFTEST=1 inverted | `run-49926497403/e2e-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` |
| hosted ladder | `run-49933814186/{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 74 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package check / fits / verify (local, package duty) | `sdk-check-string-value.log`, `sdk-fits-string-value.log`, `verify-sdk-package.py` | check `Made for 7ec3f5b`, fits `7ec3f5b  made for`, verify `1/1 package(s) verified` (package 210980 B sha256 `dbc05c88…`) |

Visual: headless (the harness launches the game with --headless and takes no screenshots), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

## Slice 26: the list typed value

**Chosen from** the slice-25 tail (`blocked(typed-value: value-types)` for list - the last value type
on the same store/readout surface), gate-first (logged in
`ports/_shared/evidence/integrateddynamics-listvalue/gate.log`). Upstream at tag `1.21.1-1.38.2`
(commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, clone at
`ports/_shared/upstream/integrateddynamics`): `ValueTypeList.java:36` names the type `list`,
`:40-41` its default is the empty list, `:50` it serializes through the list-proxy registry (not a
plain `ListTag`), and `:110-111`/`:115` a `ValueList` carries exactly ONE element value type
(`ValueTypeListProxyMaterialized` holds it; `ofAll` takes the first value's type for all). Upstream
has no list-to-redstone writer aspect (`AspectWriteBuilders.java` covers boolean and integer only),
so a list's channel contribution is 0. The `7ec3f5b` SDK has no typed-value or variable-store
surface (five grep patterns over `api-source/crates` empty; `surface.json` none) - the slice is
port-owned logic on the surfaces slices 3/4/25 proved: `runtime::TypedValue`,
`support::typed_at`/`set_typed_value`, the `variable` command and the cable channel recompute. The
jar census: the value type's programmer-screen icon model, its aspect models/textures and the lang
key `valuetype.integrateddynamics.list`; no data file declares a list variable.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### What the slice does

- **`TypedValue::List(Vec<TypedValue>)`** - a fifth variant beside `Integer`/`Boolean`/`Long`/`String`:
  `parse("list", raw)` splits comma-separated text into a homogeneous list (the first element picks
  the element type: integer, then boolean, else string; an empty element or one that does not read
  as that type refuses the whole list; the empty text is the empty list), `type_name` is `list`,
  `exact_string` is `list:[1, 2, 3]` (each element's bare rendering, joined `, `), and
  `redstone_level` is 0 (no upstream list redstone conversion).
- **Store** - `var_kind=list` with the payload in `var_list` as a `Tag::List` of element
  compounds, each of the same shape as the store itself (`var_kind` + one typed tag), decoded by
  the same recursive `typed_from_data`/`write_typed` pair; a nested list element is refused.
  `/integrateddynamics variable <pos> list <a,b,c>` (operator-only) writes it and
  `/integrateddynamics info <pos>` reads it back exact. The type gate now lists
  `integer|boolean|long|string|list`; `double` is the refused-by-name example.
- **Through the cable network** - a touching store's list contributes redstone level 0 to the
  one strongest-reading channel, so an adjacent writer emits 0 and a probe reads 0 while the store
  keeps `list:[1, 2, 3]` exact.
- **`TypedValue` operators** - a list carries none (`increment` refuses), unit-tested.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| A list serializes as a list-proxy compound and nests any value type | the store saves `Tag::List` of element compounds and carries a homogeneous list of carried scalars | this slice's subset; nested lists and operators stay blocked |
| The value type is chosen in the logic programmer with a card | the operator `variable` command writes it (slice 2's `aspect` precedent) | the logic programmer screen is gap 3 |
| Long elements are a distinct element type from integer | comma text parses as integer (the long range included); a saved long element still reads back | the text has no type prefix; the stored value keeps its type |
| The command value is one Brigadier word | the `variable` command's value is the rest of the line (`<value:text>`) | a word string is ASCII letters/digits/`_ - . +` only, so a list's commas (or a string's spaces) never reached the handler - found by the first green attempt's in-game AJ failure |

### Coverage (slice 26)

| family in the jar | state | where |
|---|---|---|
| list typed value exact (`list:[1, 2, 3]`, `list:[]`, `list:[a, b]`, `list:[true, false]`) | **tested** | unit (`a_typed_list_keeps_its_exact_elements`); e2e AJ `Variable Store at 206,101,6: variable list:[1, 2, 3]` |
| list channel contribution 0 | **tested** | e2e AJ: integer differential channel 7 first, then channel 0 inactive, probe 0, lamp dark after the list |
| mixed / malformed / nested elements refused | **tested** | unit (`a_typed_list_needs_one_element_type`); e2e AJ (`list 1,,3` -> `invalid list variable value`) |
| a list operator refused | **tested** | unit (`apply_operator` on a list) |
| type refusal (`double`) leaves the stored list | **tested** | e2e AJ (`unknown variable type`, then `list:[1, 2, 3]` re-read) |
| SELFTEST inversion names the observed value | **tested** | run 49994175347: `FAIL: AJ (list exact): the stored variable is list:[1, 2, 3], expected list:[1, 2, 4] (selftest: must fail)` + `EXIT:1` |
| double, NBT, operators, stacks | **blocked(typed-value: value-types)** | `double` refused by name in e2e S, AI and AJ; unchanged |

### Red → green (slice 26, TDD)

1. **Red** hosted run **49947746075** (`ROUTE_DECISION backend=github kind=full`; branch
   `test/github-actions-integrateddynamics` @ `fdf31fe`): `unit.log` -
   `error[E0599]: no variant, associated function, or constant named `List` found for enum
   `runtime::TypedValue` in the current scope`, `EXIT:101`; `e2e-human.log` -
   `FAIL: AJ (list exact): the stored variable is integer:7, expected list:[1, 2, 3]` + `EXIT:1`
   (the integer-7 differential passed first).
2. **Green attempt 1** run **49953012711** (`de51f88`): red in game at the same line - `list 1,2,3`
   never reached the handler because the command declared `<value:word>` and Brigadier's word
   string excludes commas (no reply at all; the newest store readout was still `integer:7`). The
   value argument is now `<value:text>` (the rest of the line).
3. **Green attempt 2** run **49961890894** (`78d3627`): the product was green - ladder fmt/clippy/
   unit/native-build all `EXIT:0`, e2e default **PASS** + `EXIT:0` (the PASS line carries the AJ
   list leg), `SELFTEST=1` inverted leg `FAIL: H: the cable's value is 15, expected 14` +
   `EXIT:1` - but the run was red: the template's inverted-leg job accepts only a failure that
   prints its marker (`(selftest, must fail)`), and this harness printed none, so it retried 3x
   and failed the job. `fail()` now appends the marker to the inverted phase's own assertion only.
4. **Green** hosted run **49978853148** (`5923cf1`): SUCCESS - fmt `EXIT:0`, clippy `EXIT:0`
   (0 warnings), **77 tests passed**, native build `EXIT:0`; e2e default **PASS** + `EXIT:0`; inverted
   `SELFTEST=1` leg `FAIL: H: the cable's value is 15, expected 14 (selftest, must fail)` + `EXIT:1`.
5. **SELFTEST=AC** hosted run **49994175347** (`c0f2d11`, `workflow_dispatch` with
   `selftest_name=AC`): SUCCESS - default leg **PASS** + `EXIT:0`; inverted leg
   `FAIL: AJ (list exact): the stored variable is list:[1, 2, 3], expected list:[1, 2, 4]
   (selftest: must fail)` + `EXIT:1`. (The first AC attempt **49985884449** errored before the
   inversion: the AC arm's unquoted list value made bash run `2,` as a command; the value is
   quoted and the run repeated.)
3. **SELFTEST=AC** hosted run **PENDING**: inverted leg `FAIL: AJ (list exact): the stored variable is
   list:[1, 2, 3], expected list:[1, 2, 4]` + `EXIT:1`.

### In-game legs (slice 26)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`). No screenshots exported by this harness (headless parsed legs
only, no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default | `github-actions-probes/integrateddynamics/run-49978853148/e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AJ (list exact, channel/probe 0, refusals leave it unchanged) |
| hosted SELFTEST=AC inverted | `run-49994175347/e2e-selftest.log` | **FAIL** `AJ (list exact): the stored variable is list:[1, 2, 3], expected list:[1, 2, 4] (selftest: must fail)` + `EXIT:1` |
| hosted SELFTEST=1 inverted | `run-49978853148/e2e-selftest-1.log` | **FAIL** `H: the cable's value is 15, expected 14 (selftest, must fail)` + `EXIT:1` |
| hosted ladder | `run-49978853148/{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 77 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package check / fits / verify (local, package duty) | `sdk-check-list-value.log`, `sdk-fits-list-value.log`, `verify-sdk-package.py` | check `Made for 7ec3f5b`, fits `7ec3f5b  made for`, verify `1/1 package(s) verified` (package 212815 B sha256 `34b676b6…`) |

Visual: headless (the harness launches the game with --headless and takes no screenshots), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

## Slice 27: the wall torches

**Chosen from** the slice-26 tail's remaining named gaps (this top-up gates four parts: the wall
torches, the Machine Reader flag booleans, the mechanical chorus variants, the chorus fluid
block/bucket), gated first per part (logged in
`ports/_shared/evidence/integrateddynamics-walltorch/gate.log`). The re-gate corrects slice 21's
verdict: the pin expresses the wall pair - `Block::wall_block`
(`crates/horizon-mod-package/src/content.rs:591`: "The wall form placed by this block's item,
another block of this mod"), proven by the pin's own wall-pair test
(`crates/horizon-client/src/mod_content_tests.rs:3714-3727`: a floor torch declares
`"wall_block":"sconce:wall"`, the wall block is `{"template":"minecraft:redstone_wall_torch","item":false}`,
and the wall's item and pick item are its floor owner's). `minecraft:wall_torch` is a vanilla
block (`horizon:class/wall_torch`) and the wall torch survives on the solid face opposite its
facing (`crates/horizon-world/src/level/survive.rs:277-280`). Upstream at tag `1.21.1-1.38.2`
(commit `807508c`): the jar's two wall blockstates carry four `facing=` variants and the block
models parent `block/wall_torch` with the carried torch textures; there is no wall lang key,
item model or loot table (the wall form has no item and shares the floor torch's name, as
vanilla wall torches do). The other three parts stay as gated: the energy backend still has no
can-receive/can-extract read (`host/fluids_energy.rs` exposes amount/capacity/transactional
insert/extract only), the mechanical machines are menril-hardcoded (`resin_mb` with no fluid
identity), and the pin's world-fluid surface derives block/bucket ids from the fluid id
(`liquid_chorus`/`liquid_chorus_bucket`) where upstream ships
`block_liquid_chorus`/`bucket_liquid_chorus` (already carried as a plain item), so it needs an
id ruling before it can be carried.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### What the slice does

- **The two wall blocks** - `menril_torch_wall` and `menril_torch_stone_wall` declared on
  `minecraft:wall_torch` with the floor torch's properties and `"item": false`; the two floor
  torch declarations gain `"wall_block"` pointing at them, so the torch item places the wall
  form when clicked on a wall (the pin's standing/wall item pair).
- **Assets** - the jar's two wall blockstates and two wall block models, carried verbatim.
- **Loot** - two port-written self-drop tables (the wall form drops its floor torch; the jar
  ships none, and vanilla wall torches drop the torch too).
- **Runtime** - `MENRIL_WOODSET_BLOCKS` grows to 14 (both wall ids) and `menril_torch_light`
  answers 14 for them; the refusal test now uses an invented id (`menril_button`).

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The wall torch has no loot table in the jar | a self-drop table to the matching floor torch | vanilla wall torches drop the torch; every carried block here has its own table (slice 14/22 precedent) |
| Each block class configures its own strength/sound | the wall forms mirror the floor torch's declared properties | the same material family, and per-class constants are unreadable from the jar without decompiling |
| A block entity's tank is a `Capabilities.FluidHandler.BLOCK` | the chorus fluid block/bucket is not carried | the pin derives its own block/bucket ids from the fluid id (gate log) |

### Coverage (slice 27)

| family in the jar | state | where |
|---|---|---|
| `menril_torch_wall` place/readback exact `[facing=north]` | **tested (hosted)** | run 50073327711 AK: `the menril wall torch reads: integrateddynamics:menril_torch_wall[facing=north]` |
| `menril_torch_stone_wall` place/readback exact `[facing=south]` | **tested (hosted)** | AK: `the menril stone wall torch reads: integrateddynamics:menril_torch_stone_wall[facing=south]` |
| the wall pair: the floor torch item places the wall form | **tested (hosted)** | AK: `place reply: {... "block":"integrateddynamics:menril_torch_wall","state":"integrateddynamics:menril_torch_wall[facing=west]" ...}`, re-read same |
| the wall form drops the floor torch | **tested (hosted)** | AK: `wall torch break: {"drops":{"integrateddynamics:menril_torch":1},"picked_up":{}}` |
| SELFTEST inversion names the observed wall state | **tested (hosted)** | run 50073327711: `FAIL: AK (wall pair): the placed wall torch is integrateddynamics:menril_torch_wall[facing=west], expected integrateddynamics:menril_torch_wall[facing=east] (selftest: must fail)` + `EXIT:1` |
| `isreceiver` / `isprovider` | **blocked(no-canReceive-read/no-canExtract-read)** | re-gated at `7ec3f5b`, unchanged |
| mechanical chorus recipes | **not carried** | gate log: the mechanical machines stay menril-only |
| `block_liquid_chorus` fluid block, bucket interaction | **not carried** | gate log: the pin's world-fluid ids deviate from upstream's; needs a ruling |

### Red -> green (slice 27, TDD)

1. **Red** hosted run **50012523365** (`ROUTE_DECISION backend=github kind=full`; branch
   `test/github-actions-integrateddynamics` @ `2555005`): `unit.log` -
   `test result: FAILED. 75 passed; 2 failed` naming
   `runtime::tests::the_menril_woodset_is_exactly_the_jar_ids` and
   `runtime::tests::menril_torch_light_is_the_vanilla_torch_level`, `EXIT:101`;
   `e2e-human.log` - `Unknown block type 'integrateddynamics:menril_torch_wall'`, then
   `FAIL: AK (menril wall torch): the cell reads minecraft:air, expected integrateddynamics:menril_torch_wall[facing=north]`
   + `EXIT:1`.
2. **Green attempt 1** run **50022856712** (`894f88d`): ladder green (77 passed, clippy 0
   warnings, fmt `EXIT:0`); e2e red at the pairing leg - `FAIL: AK: cannot aim at the wall
   block's west face: block [197, 101, -10] is 338.0 blocks away, out of reach (5.0)` - the aim
   origin is frozen late in this harness (the O-phase note). The AK leg moved right after the Y
   menril chain and the pairing now uses `ctl place` (clicks a solid neighbour's face) instead
   of `look-at-block` + `interact`.
3. **Green attempt 2** run **50035291685** (`781a938`): the pair placed exact
   (`"state":"integrateddynamics:menril_torch_wall[facing=west]"`, read back the same) but the
   run failed on `AK: the held menril torches are 2 after placing, expected 1` - creative mode
   does not consume the placed item; that count leg was dropped and the drop is asserted from
   the survival break instead.
4. **Green attempt 3** run **50044347109** (`503210a`): AK fully green (both readbacks, the
   pair, the break drop); the run failed later in untouched code at
   `AC (mech basin resin channel): the cable's value is 0, expected 15`.
5. **Green** run **50056179860** (`503210a`, the same bytes): SUCCESS - 77 tests, e2e default
   **PASS** + `EXIT:0`, `SELFTEST=1` inverted `FAIL: H: the cable's value is 15, expected 14 (selftest, must fail)`
   + `EXIT:1` (the AC line above was a flake: the same bytes pass it).
6. **Final AE** run **50073327711** (`9b60ae3`, `workflow_dispatch -f selftest_name=AE`, the
   hosted package template): SUCCESS - 77 tests, the package built twice byte-identical,
   check/fits `EXIT:0`, e2e default **PASS** + `EXIT:0`, the AE inverted leg
   `FAIL: AK (wall pair): the placed wall torch is integrateddynamics:menril_torch_wall[facing=west], expected integrateddynamics:menril_torch_wall[facing=east] (selftest: must fail)`
   + `EXIT:1`.
7. **Final package** run **50082396032** (`16ca8ec`, the docs head carrying the current
   README so the packed README matches the tree, `workflow_dispatch -f selftest_name=AE`):
   SUCCESS - 77 tests, the package built twice byte-identical (**215840 B** sha256
   `fb811c29…`), check/fits `EXIT:0`, e2e default **PASS** + `EXIT:0`, the AE inverted leg the
   same AK failure + `EXIT:1`; `gh-slice.sh mirror` deployed it and
   `verify-sdk-package.py` reports `1/1 package(s) verified`.

### In-game legs (slice 27)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`). No screenshots exported by this harness (headless parsed legs
only, no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default | `github-actions-probes/integrateddynamics/run-50082396032/e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AK (both wall readbacks, the wall pair, the break drop) |
| hosted SELFTEST=AE inverted | `run-50082396032/e2e-selftest.log` | **FAIL** `AK (wall pair): the placed wall torch is integrateddynamics:menril_torch_wall[facing=west], expected integrateddynamics:menril_torch_wall[facing=east] (selftest: must fail)` + `EXIT:1` (re-proven from run 50073327711) |
| hosted SELFTEST=1 inverted | `run-50056179860/e2e-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14 (selftest, must fail)` + `EXIT:1` |
| hosted ladder | `run-50073327711/{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 77 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `run-50082396032/{package-build,package-2,package-check,package-fits}.log`, `package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=fb811c29…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 215840 B sha256 `fb811c29…` (the final bytes, README current; the earlier 8abf1643… build carried the stale repo README) |

Visual: headless (the harness launches the game with --headless and takes no screenshots), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

## Next slice

The Block Reader's string aspects `dimension` and `biome` are landed (slice 33): a
Block Reader with one of those aspects selected produces a string typed value that
the cable network carries into every touching Variable Store (the reader-to-variable
bridge the remaining typed aspects need), while its channel contribution stays 0 (no
upstream string-to-redstone conversion). `dimension` reads the level's dimension id
(`minecraft:the_end` in the End arena) and `biome` the key at the target, proved by
changing the target's biome cell: plains then desert read back exactly. The `blocks`
info line lists both as text beside the five integer aspects, and an uncarried Block
aspect (`tile`, the block entity's NBT) is refused by name. The Entity Reader's
`entities`/`players`/`entity`/`itemframecontents` aspects and the Block Reader's
`block` object / `tile` NBT stay `blocked(typed-value: value-types)` (the store
carries scalars and lists, not objects/NBT); the logic programmer screen and the
typed-value parts stay `blocked(typed-value: <part>)`; the Machine Reader's
`isreceiver`/`isprovider` stay `blocked(no-canReceive-read/no-canExtract-read)`; the
chorus world-fluid block/bucket stays not carried pending an owner ruling on the
pin's id model.

The next slice: the **World Reader's `time` long aspect** through the same bridge
(`Aspects.java:802-805`, `read.long.world.time` reads `Level.getDayTime`; the port
already carries long typed values, slice 4). In-game assertion: a cable with a World
Reader on the up face and a Variable Store touching it, `aspect up time`, the store
reads `long:6000` exact after `/time set noon` and `long:18000` after `/time set
midnight` while the cable channel stays 0; then `totaltime` (`getGameTime`,
`:806-809`) reads an exact long at least the day time. SELFTEST demands a wrong long
and the leg fails naming the observed one.


## Pin migration to `0a875da` (2026-11-21)

The campaign pin moved from `0b14f8a` to
**`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`** (Nightly 2026-11-20; mixins
`e59da909…` unchanged, package format 6, content API 0.2). This package declares
the new pin, and `cargo horizon-mod` switched `.horizon/sdk/` to
`0a875da` (`sdk.json` build = the new commit).

- **No source change was needed for the API delta**: the new surface's breaking
  change is a leading `dimension: &'a str` on `attack_entity`, `entity_interact`
  and `hanging_break`, none of which this port implements.
- `fits` direction flipped: `--build 0a875da` prints `made for` (the pin itself,
  a tautology) and `--build 0b14f8a` prints `fits` — the run that proves the
  package still compiles against a *different* build.
- The additive API in the new release (`structures_at`, density functions,
  `set_velocity`, `reset_goals`, BlockStates properties, `set_display`) was **not**
  used: it is outside this slice.



## Migration to the SDK format

*Written 2026-11-18 for this port, the third large one after `imfast` (and the
`twilightforest` reference). Pins: nightly
**`0b14f8acfd97fa2c750e42795249dcc981178ca4`**, mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, launcher 0.2.78,
`cargo-horizon-mod` from `horizon-rust/horizon@main`.*

**Why.** Horizon's mod-API merge (#16941, launcher ≥ 0.2.70, PR #17992) retired
`.hnmod`; the registry closed every `.hnmod` submission on 2026-11-18. The new
unit is **one flat `.hmod`**: content, code, or both, in one package. A port
with carried content needs **no embedded-content trick any more** — the AE2
`content_root` pattern is dead with the container that needed it.

### 0. Read the surface before writing glue

```sh
cargo horizon-mod new /tmp/opencode/<id>-new --template native   # fetches .horizon/sdk/
cargo horizon-mod hooks <text>                                   # search the catalog offline
```

The declaration the generator reads is
`.horizon/sdk/api/crates/horizon-mod-vocab/src/hooks/<name>.rs`; the **generated**
`Hooks`/`BlockPart`/`BlockEntityPart` traits, every event struct and every
dispatch function are in
`.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated.rs`. Host
methods are one file per area in `.../src/host/`, and the **handle** methods
(what a mod actually calls for levels and block entities) are in
`generated/mod_api_generated_host.rs`. Read those three, do not guess.

### 1. Files created

| Path | What it is |
|---|---|
| `horizon-mod.toml` | the only manifest and the only identity |
| `Cargo.toml` | one crate; its only dependency is `horizon-mod-api` from `.horizon/sdk/` |
| `src/lib.rs` | the one `#[mod_api::horizon_mod] impl Hooks`, the cable's `BlockPart` + `BlockEntityPart`, and `pub mod runtime; mod support;` |
| `src/runtime.rs` | the port's pure logic, **copied byte-for-byte** (`cp`, then `cmp`, then the packaged copy compared too) |
| `src/support.rs` | the glue: network recompute, block-entity value, the part placement, the commands, and 6 tests of the state parser |
| `assets/integrateddynamics/`, `data/integrateddynamics/`, `data/c/` | the carried content, at the package root (moved from `content/`) |
| `LICENSE`, `LICENSE-NOTICE.md` | the licence travels inside the package |
| `.gitignore` | `/target`, `/.horizon`, `/Cargo.lock` |

### 2. Files deleted (and where the evidence went)

| Deleted | Why | Kept as evidence |
|---|---|---|
| `mixins/integrateddynamics/` (`horizon-mixin.toml`, `runtime.rs`, `support.rs`, one helper per hook, `data/`) | the container is retired; `runtime.rs` moved to `src/` | `ports/_shared/evidence/integrateddynamics/retired-hnmod-0.1.0/` |
| `integrateddynamics.hnmod` (25,152 B, `b9fb347e…`) | unloadable on launcher ≥ 0.2.70 | same folder + `SHA256SUMS` |
| `content/` (its `.hmod` 13,865 B `dc8f63ec…`, manifest) | one package now; the content moved to `assets/` + `data/` | same folder |
| `compatibility.json`, `rust-toolchain.toml` | `[native]` in the manifest is the pin; the launcher decides the toolchain | same folder |
| `tools/horizon.py`, `package.py`, `package.sh`, `assemble_content.py`, `audit/`, `test_template.py`, `test_stage.py`, `probe-embedded-load.sh`, `hmod-load.sh` | staging, `.hnmod` packaging and the embedded-content probe are gone; the content is checked by `cargo horizon-mod check` on the package | same folder |
| `.github/workflows/ci.yml` | the template's scaffold: it checked out `horizon-mixins` at `compatibility.json`'s revision and ran `tools/test_template.py`, neither of which exists any more — a red badge for a retired format | not kept (the SDK ladder is in §6 and the verification table) |
| `Cargo.lock` | packed otherwise (trap 5); no registry dependency of this mod's own | not kept |

**Kept:** `tools/e2e.sh` (its assertions are format-independent; it needs
`GAME=`), `tools/notice.py`, `notes.md`, `FINDINGS.md`, `VALIDATION.md`,
`README.md`.

### 3. Manifest mapping

| Old | New |
|---|---|
| `horizon-mixin.toml` `[mod] id` | `horizon-mod.toml` `id` (also the resource namespace) |
| `[mod] version = "0.1.0"` | `version = "0.2.0"` — a **new** version for the resubmission |
| `[mod] priority = 100` | gone; ordering is `#[listener(priority = …)]` |
| `[compatibility] horizon_revision = "1d63e0a5…"` | `[native] horizon = "0b14f8acfd97fa2c750e42795249dcc981178ca4"` |
| bundle's mixins revision `5a64af93…` | `[native] mixins = "e59da9094f0c2fdda6c627fe9eff22dec6a906f0"` — **it moved too** |
| — | `[native] game = "26.3"` |
| `[[module]]` runtime/support | **no plan section**: `src/runtime.rs` and `src/support.rs` are ordinary modules |
| 10 `[[injection]]`s + helper files + `bindings` | `Hooks`/`BlockPart`/`BlockEntityPart` methods (table below) |
| `horizon-native.json` | gone (the manifest is the only one) |
| content `horizon-mod.toml` inside `content/` | gone; one manifest, one package |
| — | `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]`, `license`, `homepage`, `issues`, `authors` |

`side = "both"` is the **installation** side (an integrated server belongs to the
client installation); `capabilities = ["registries"]` is the one value the
schema allows even for a mod that registers little.

### 4. Helper → hook table (every old helper, mapped)

| Old (`.hnmod`) | New (SDK) | Kept or gap |
|---|---|---|
| `block_entity.rs` — `native_block_entity` HEAD, `(id, Compound)` | `BlockEntityPart::block_entity(&self, LevelSide, &mut BlockEntityEvent) -> Option<Compound>` on the cable Part | **kept** (replacement contract; the declaration owns the type id) |
| `block_entity_ticks.rs` — `native_block_entity_ticks` | `BlockEntityPart::block_entity_ticks(&self, &dyn Host, &mut BlockEntityTicksEvent)` → `event.ticks = true` | **kept** |
| `block_entity_tick.rs` — `native_block_entity_tick` | `BlockEntityPart::block_entity_tick(&self, &mut dyn ServerHost, &mut BlockEntityTickEvent)` → queue `(host.dimension(), event.pos)` | **kept** (the event's `entity` view is unused — the writes happen at the level tick) |
| `level_tick.rs` — `native_level_tick_post` | `Hooks::level_tick_post(&self, HostSide, &mut LevelTickPostEvent)`; `event.level` is a `LevelRef` | **kept** |
| — (new) | `Hooks::level_unload(&self, &mut ServerHost, &mut LevelUnloadEvent)` → drop that level's queued ticks and channel mirror | **added** (the mirror is new state; this is its cleanup) |
| `block_signal.rs` — `native_block_signal` | `BlockPart::block_signal(&self, &dyn LevelHost, &mut BlockSignalEvent)`; `event.dimension/pos/state/face/direct/signal` | **kept** — and now richer: the event carries the dimension, so no string lookup |
| `is_signal_source.rs` — `native_is_signal_source` | `BlockPart::is_signal_source(&self, &dyn LevelHost, &mut IsSignalSourceEvent)` | **kept** |
| `right_click.rs` — `native_right_click_block` (global, `canceled`) | `BlockPart::use_item_on(&self, &mut ServerHost, &mut UseItemOnEvent) -> Option<InteractionResult>` (`event.click: &BlockClick`) | **kept, and scoped**: the moment now belongs to the cable block, and vanilla's own `useOn` ordering applies |
| `register_commands.rs` — `NativeCommand` strings | `Hooks::register_commands(&self, &mut ServerHost, &mut RegisterCommandsEvent)` pushing `mod_api::Command::new("… <pos:block_pos>")` | **kept** |
| `perform_command.rs` — `(player, command, ran)`, string split | `Hooks::run_mod_command(&self, &mut ServerHost, &mut RunModCommandEvent) -> Flow` with **typed** `CommandInvocation` (`literals`, `argument("pos") = BlockPos`) and `host.commands().feedback(Text)` | **kept, typed** |
| `support.rs` — the glue module | `src/support.rs` (same role, same split: state, network, commands) | **kept** |
| `runtime.rs` — pure rules | `src/runtime.rs`, **byte-identical** | **kept** |
| `embedded_content.rs` — `content_root` HEAD, wrote the built `.hmod` to `.horizon-cache/` | — | **gap closed, not needed**: content ships in the same package's `assets/` + `data/` |
| `game.native_neighbor_signal(dimension,pos)` (strongest of six) | `LevelRef::signal(host, pos, direction)` — the per-face read | **improved**: the 0.1.0 deviation is withdrawn |
| `game.native_block_property(pos, key)` | `LevelRef::block_property(host, pos, key)` | kept |
| `game.native_block(pos) == CABLE` | `LevelRef::block(host, pos)` then `BlockKey::id(host) == CABLE` | kept (a `String` per neighbour; the walk is ≤ 1024) |
| `native_set_block_property_with(pos, …, UPDATE_CLIENTS)` | `ServerHost::set_block_property(pos, key, value)` | kept (the no-flags form is a no-op when unchanged) |
| `native_update_signal_neighbors(dimension,pos)` | `LevelRef::update_neighbors(host, pos, source_state, NeighbourUpdate::Neighbours)` | kept |
| `native_take_items(&held, 1)` | `ItemPlace::PlayerHand { player, hand }.extract(host, tx, &ItemResource::of(stack), 1)` inside `host.transaction(..)` | kept (creative hands give without losing, as before) |
| `native_feedback` / `native_acting_player().game_mode` | `PlayerRef::tell(host, Text::literal(..))` / the engine's own extract rules | kept |
| `native_register_commands` at API 8 floors | none: the SDK is the floor (`[native]` pins it) | — |

### 5. What the new API changed in the behaviour

- **A block-scoped moment is a Part.** `block_signal`, `is_signal_source`,
  `use_item_on`, `block_entity*` have **no `Hooks` method** — they are
  `BlockPart`/`BlockEntityPart` methods, and the Part must be attached in
  `Hooks::register` (`block_key` → `attach_block_part`; `declare_block_entity_type`
  → `attach_block_entity_part`). This is why a naive port that writes
  `fn block_signal` on `Hooks` does not compile.
- **The reader is upstream-faithful again.**
- **Commands are typed**, so the harness no longer splits a string; the three
  usages are declared once and `argument("pos")` is a `[i32; 3]`.
- **Placement is `use_item_on`**, so the click arrives with the hand, the stack
  and the face instead of a boolean `canceled`.
- **Hot hooks must not read the world.** `block_signal` is asked "very often,
  from inside the level's update", so the channel value is mirrored in memory
  (written at `level_tick_post`) and the parts come from a memoized
  state-string parse rather than a block-entity read.

### 6. Build and check (the ladder for an SDK package)

`build-slot.sh` runs the command in the **campaign root**, not the port, so
every step names the port explicitly:

```sh
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-id --port ports/integrateddynamics \
    --step test -- env -C ports/integrateddynamics CARGO_INCREMENTAL=0 cargo test
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-id --port ports/integrateddynamics \
    --step lint -- env -C ports/integrateddynamics CARGO_INCREMENTAL=0 cargo clippy --all-targets -- -D warnings
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-id --port ports/integrateddynamics \
    --step fmt -- env -C ports/integrateddynamics cargo fmt --check
rm -f ports/integrateddynamics/Cargo.lock            # trap 5
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-id --port ports/integrateddynamics \
    --step build -- env -C ports/integrateddynamics CARGO_INCREMENTAL=0 cargo horizon-mod build
cp ports/integrateddynamics/target/horizon-mod/integrateddynamics.hmod ports/integrateddynamics/
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-id --port ports/integrateddynamics \
    --step check -- env -C ports/integrateddynamics cargo horizon-mod check integrateddynamics.hmod
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-id --port ports/integrateddynamics \
    --step check -- env -C ports/integrateddynamics cargo horizon-mod fits integrateddynamics.hmod --build nightly
```

`BUILD_LOCAL=1` is not optional here (trap 17). The gate order that makes this a
migration rather than a rewrite: **`cargo test` green with `src/runtime.rs`
byte-identical *before* the glue was written** — the first run of the new crate
compiled `runtime` alone (12 tests, `sdk-test-runtime-only.log`), and only then
were `lib.rs`/`support.rs` filled in.

### 7. Traps (all hit in this migration)

1. **`build-slot.sh` runs in the campaign root.** `cargo test` there answers
   `could not find Cargo.toml`; pass `env -C ports/<id> …` (or `cd` inside a
   `bash -c`). The old ladders' `python3 tools/horizon.py …` worked because
   that tool `chdir`s itself.
2. **The remote runner can report success for a run that never happened.**
   The first attempt was forwarded, its `cd /home/deepseek/atm10/integrateddynamics`
   failed, and the exit status was **0** with only a `bash: cd: …` line in the
   log. Use `BUILD_LOCAL=1` for SDK packages and read the log's tail — a build
   verdict is the `released slot` line plus the tool's own output.
3. **Level reads are handle methods, not host methods.** `level.block(host,pos)`,
   `level.block_state(host,pos)`, `level.block_property(…)`, `level.signal(…)`,
   `level.update_neighbors(…)`, `level.best_neighbor_signal(…)` live on
   `LevelRef` (the backend); `host.block_entity(level,pos)` is a host method.
   Mixing them fails with "no method named `level_block`".
4. **`LevelHost` (the block-signal hooks) can read no block entity and no state
   property.** It has `state_string`, `state_block`, `signal`, `block_state`.
   Hence the in-memory channel mirror and the memoized state→parts parse.
5. **`JavaString` is not exported.** `Compound` is `BTreeMap<JavaString, Tag>`;
   build a `Tag::Compound(..)` to read with `Tag::get(&str)`, and insert with
   `entries.insert(VALUE_TAG.into(), Tag::Int(..))` — the key type is inferred.
6. **`HashSet`/`HashMap` `new` is not const at this toolchain.** A static cache
   is `Mutex<Option<…>>` with `get_or_insert_with`, not `Mutex::new(HashMap::new())`.
7. **A `Part` cannot see the `Hooks` instance.** Cross-call state must be a
   `static` (here `Mutex<Option<State>>`); the mod struct is only for what the
   `Hooks` methods need.
8. **`Hooks` has no per-block methods** (see §5): a `fn block_signal` on `Hooks`
   is E0407. Attach the Part in `register`.
9. **`block_entity` returns `Option<Compound>` and the *declaration* owns the
   type id** — return `Some(Compound::new())` for the cable, and declare the
   type with `declare_block_entity_type("cable", vec!["integrateddynamics:cable".into()])`.
10. **`check --json` reports `capabilities: []`** while the manifest has
    `capabilities = ["registries"]` and `uses.json` records `capability:registries`.
    That is the report's summary, not a defect; do not "fix" the manifest.
11. **`uses.json` is text-based and over-approximates.** It lists
    `hook:command`/`method:Hooks::command` and `EntitiesHost::entity` because the
    source mentions `Command::new`/`entity`; treat it as a usage sketch, not as a
    subscription list.
12. **`cargo fmt --check`, never `--all`**: `.horizon/sdk` is a path dependency
    and the SDK's own files are not formatted for this crate.
13. **`Cargo.lock` changes the artifact.** `cargo test`/`clippy` write one; the
    packer then adds it and the sha changes. `rm -f Cargo.lock` right before
    `cargo horizon-mod build`, and `/Cargo.lock` in `.gitignore`. The delivered
    package has **no** `Cargo.lock` (40 entries).
14. **A stale package is easy to ship.** The first package here was built before
    a last `cargo fmt`/glue edit and its sha (`7a006271…`) no longer matched the
    sources; the rebuild gave `3c15622a…`, and a later `README.md` edit (it is
    **packed**) gave the delivered `4723b651…`. Rebuild after *any* edit — source
    **or** a packed root file — and compare `cmp`/sha, not timestamps.
15. **No `rust-toolchain.toml`, no `icon.png`.** The pinned commit decides the
    toolchain; the icon is optional and this port has none.
16. **The carried content must be at the package root** (`assets/<id>/`,
    `data/…`), not under `content/`; the packer refuses stray package paths and
    silently ships only what it knows.

### What is family-wide glue, and what is this mod only

For `integratedtunnels`, `integratedcrafting`, `integratedterminals` and
`integratedscripting`, which are built from this port as the parent pattern:

**Family-wide (copy it):**

1. the single-package layout and manifest (`api = "0.2"`, `side = "both"`,
   `capabilities = ["registries"]`, `[native]` with both 40-hex commits), the
   `pub mod runtime; mod support;` split, `.gitignore`, licence files inside the
   package, and the "`runtime.rs` byte-identical" rule;
2. the **Part declaration pattern**: one `BlockPart`/`BlockEntityPart` type per
   family block, attached in `Hooks::register` with `block_key` +
   `declare_block_entity_type` + `attach_block*_part`; a moment that belongs to
   that block is a Part method, never a `Hooks` method;
3. the **network-state pattern**: queue `(dimension, pos)` in
   `block_entity_tick` (the tick must not write), recompute at
   `level_tick_post`, read inputs with the per-face `LevelRef::signal`, write the
   saved compound once per change, notify with `LevelRef::update_neighbors`,
   mirror the hot answer for `block_signal`, and drop it in `level_unload`;
4. the **harness-command pattern**: typed `Command::new("id sub <arg:block_pos>")`
   usages, one `run_mod_command` dispatcher, `Commands::feedback` for replies,
   and a dimension guard before any `set_block_property`;
5. the **carry pattern**: content at the package root; no embedded-content
   injection any more;
6. the build/check ladder and the traps above.

**This mod only (re-derive per child):**

1. the cable's six `part_<face>` properties + `status` (a child block has its
   own state table, so its own `parts_from_state_string` shape);
2. the redstone channel semantics (`channel_value`, `signal_for_face`,
   `status_for`, the reader/writer parts) — the tunnels' items/fluids/energy
   channels are a different value model;
3. `use_item_on` placing a *part item* onto a cable face, and the
   `integrateddynamics:part_*` item ids;
4. the `/integrateddynamics …` subcommands and their exact wording (the e2e
   asserts them).

### The in-game run (launcher-built game)

The migration could not run in game (the launcher was not installed); since
2026-11-18 `ports/tools/launcher-game.sh` builds a game from the SDK with the mod
compiled in, so both the block-entity-through-the-declared-type risk above and
the typed command path are **verified**, not risks: phases A–G pass in the End
and H–P in the Overworld (see [the in-game ladder](#the-in-game-ladder)).

```sh
ports/tools/launcher-game.sh build integrateddynamics
eval "$(ports/tools/launcher-game.sh env integrateddynamics)"
ports/tools/build-slot.sh run --job W1-integrateddynamics --port ports/integrateddynamics \
    --step e2e -- bash ports/integrateddynamics/tools/e2e.sh
```

## Upstream defects fixed

None found in this slice. The 0.1.0 record listed "the pin has no per-face
redstone read" as an **API** gap, not an upstream defect; the SDK closes it, so
the reader is now upstream's own target-face read and the deviation table above
records the withdrawal. Nothing was copied from a Java defect, and nothing was
"fixed" that upstream does on purpose.

## Review fixes (2026-11-18)

The registry reviewer's source review of PR #1172 (`var/review-all/1172-integrateddynamics.md`) left
three findings; all three are fixed in **0.2.1** (`40156 B`, sha256 `d1c04daf2f8e20bc4726f903d9ec60752173e00f24ba4ae9367561b3441e2153`).

- **`src/support.rs:368` — the level-0 `/integrateddynamics part` command changed any loaded cable
  with no reach, ownership, build permission or part cost.** The command now requires the operator
  level (2); an ordinary player places parts with the item through `BlockItemPart::use_item_on`,
  which pays the item and needs reach (that path is unchanged and is what the e2e's step G checks).
  The harness scenario runs the debug command as an operator (`ctl command "op @a"`), as a server
  admin would.
- **`src/support.rs:203` — a capped network walk was repeated for every queued cable of the same
  oversized network in one tick.** The cap returned a start-dependent subset and only the cells of
  that subset entered `done`. Every walk's cells (including a capped one's) now enter `done`, and a
  per-level-tick cell budget (`Budget`, four `MAX_NETWORK` walks) defers the starts that do not fit
  to the next tick instead of re-walking the giant network. Test:
  `support::tests::one_level_tick_spends_a_bounded_cell_budget` (all-or-nothing take; the fifth
  network is deferred).
- **`src/support.rs:230` — the cached redstone map kept every ticked cable position until the level
  unloaded, removed cables included.** `Hooks::block_changed` now drops a cable's cached value and
  queued tick when the cable state is replaced by another block, and `Hooks::chunk_unload` drops
  every cached position in the unloaded chunk. Tests:
  `support::tests::a_stored_cable_belongs_to_the_chunk_it_is_in` (floor division, so `-1` is chunk
  `-1`); the pruning path is exercised in game by the e2e (a cable replaced, a part removed).

**In-game leg:** `ports/tools/launcher-game.sh run integrateddynamics` → `PASS` + `E2E EXIT:0`,
control (the same Nightly, no package) `FAIL: no /integrateddynamics info reply` + `EXIT:1`,
recorded in `ports/_shared/evidence/integrateddynamics-e2e/`.

## Migration note: one Part type per block

The engine refuses one part type attached to a block id twice ("… is attached to
`integrateddynamics:cable` twice"). This package attached `Cable` as both the block Part and the
block-entity Part, so it crashed at load; the block-entity half is now `CableEntity` (registered as
`"cable_entity"`). Fixed in 0.2.1 and proven by the in-game leg above.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Verification

Every command ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1`,
`CARGO_INCREMENTAL=0`, no bare `cargo` outside a lease, and no `--target-dir`.
Logs: `ports/_shared/evidence/integrateddynamics/`.

| Step | Command | Result |
|---|---|---|
| **0.2.3 tests (recut)** | `cargo test` at `11cd443` | **28 passed**, 0 failed (20 runtime + 8 support) — `repin-11cd443/sdk-test-forwarded.log` (red: `sdk-test-red.log`, E0433 exit 101) |
| **0.2.3 lints** | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings**, forwarded — `repin-11cd443/sdk-clippy-forwarded.log` |
| **0.2.3 formatting** | `cargo fmt --check` | clean, forwarded (forwarded check first failed with diffs; scoped-local `cargo fmt` for that exact step, then forwarded check clean) — `repin-11cd443/sdk-fmt.log` |
| **0.2.3 reproducibility** | `rm -f Cargo.lock` before each build, `cmp` both | **byte-identical** (`3f618cb5…a28ed`) — `repin-11cd443/build1-local.log`, `build2-local.log` |
| **0.2.3 package check** | `cargo horizon-mod check integrateddynamics.hmod` | exit 0, forwarded — `repin-11cd443/sdk-check-forwarded.log` |
| **0.2.3 fits, the pin** | `cargo horizon-mod fits … --build 11cd443` | `11cd443  made for` — `repin-11cd443/sdk-fits-local.log` (forwarded fits failed exit 2 on the remote SDK download, `sdk-fits-forwarded.log`) |
| **0.2.3 fits, a different build** | `cargo horizon-mod fits … --build 0a875da` and `--build 0b14f8a` | **unavailable at this pin**: `error: no SDK release for a build starting 0a875da` / `…0b14f8a` (exit 2, `sdk-fits-different-build.log`) — the 11cd443 channel carries no retired-build SDK, so no different-build fits leg can be run; the pin-leg above is the fits proof |
| **0.2.4 tests (long)** | `cargo test` at `11cd443` | **30 passed**, 0 failed (22 runtime + 8 support) — `integrateddynamics-longvalue/sdk-test-forwarded.log` (red: forwarded `sdk-test-red-forwarded.log`, E0599 exit 101) |
| **0.2.4 lints** | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings**, forwarded — `integrateddynamics-longvalue/sdk-clippy-forwarded.log` |
| **0.2.4 formatting** | `cargo fmt --check` | clean, forwarded (forwarded check first failed with two diffs, exit 1; those exact diffs applied, then forwarded check clean) — `integrateddynamics-longvalue/sdk-fmt-forwarded.log`, `sdk-fmt.log` |
| **0.2.4 reproducibility** | `rm -f Cargo.lock` before each build, `cmp` both | **byte-identical** (`a9347081…cc1`, 56,323 B) — `integrateddynamics-longvalue/build1-forwarded.log`, `build2-forwarded.log` (both forwarded) |
| **0.2.4 package check** | `cargo horizon-mod check integrateddynamics.hmod` | exit 0, forwarded — `integrateddynamics-longvalue/sdk-check-forwarded.log` |
| **0.2.4 fits, the pin** | `cargo horizon-mod fits … --build 11cd443` | `11cd443  made for` — forwarded fits failed exit 2 (`no SDK release`), scoped-local for that exact step — `integrateddynamics-longvalue/sdk-fits-forwarded.log`, `sdk-fits-local.log` |
| **0.2.4 fits, a different build** | `cargo horizon-mod fits … --build 0a875da` | **unavailable at this pin**: `error: no SDK release for a build starting 0a875da` (exit 2, scoped-local) — `integrateddynamics-longvalue/sdk-fits-different-build.log`; the pin-leg above is the fits proof |
| **0.2.5 tests (inventory reader)** | `cargo test` at `11cd443` | **34 passed**, 0 failed (26 runtime + 8 support), forwarded with `BUILD_LOCAL` unset — `integrateddynamics-inventoryreader/sdk-test-forwarded.log` (red: forwarded `sdk-test-red-forwarded.log`, E0599/E0433/E0425 exit 101) |
| **0.2.5 lints** | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings**, forwarded — `integrateddynamics-inventoryreader/sdk-clippy-forwarded.log` |
| **0.2.5 formatting** | `cargo fmt --check` | clean, forwarded (forwarded check first failed exit 1 with diffs; scoped-local `cargo fmt` for that exact step — the fmt-diffs precedent — then forwarded check clean) — `integrateddynamics-inventoryreader/sdk-fmt-forwarded.log`, `sdk-fmt-local.log` |
| **0.2.5 reproducibility** | `rm -f Cargo.lock` before each build, `cmp` both | **byte-identical** (`2de8a608…28888`, 61,544 B) — `integrateddynamics-inventoryreader/build1-forwarded.log`, `build2-forwarded.log` (both forwarded) |
| **0.2.5 package check** | `cargo horizon-mod check integrateddynamics.hmod` | exit 0, forwarded: `integrateddynamics 0.2.5`, 61544 bytes, SHA-256 above — `integrateddynamics-inventoryreader/sdk-check-forwarded.log` |
| **0.2.5 fits** | `cargo horizon-mod fits … --build nightly` | exit 0, `f1bb66f  fits`, forwarded — `integrateddynamics-inventoryreader/sdk-fits-forwarded.log` |
| **0.2.5 launcher build** | `launcher-game.sh build integrateddynamics` | forwarded failed exit 127 (relative path) then exit 10 (remote ALSA/udev dev files missing) — the launcher127-10 precedent; scoped-local for that step: `native build nightly-2026-12-06-11cd443 on 11cd443: integrateddynamics 0.2.5` (`native-11cd443-a8fa0dd55466`) — `integrateddynamics-inventoryreader/launcher-build-forwarded.log`, `launcher-build-forwarded2.log`, `launcher-build-local.log` |
| **0.2.6 tests (fluid reader)** | `cargo test` at `11cd443` | **38 passed**, 0 failed (30 runtime + 8 support), forwarded with `BUILD_LOCAL` unset — `integrateddynamics-fluidreader/sdk-test-forwarded2.log` (red: forwarded `sdk-test-red-forwarded.log`, E0599/E0433/E0425 ×28 exit 101; the first forwarded attempt's `env -C` form failed exit 125, the slice-3 test precedent) |
| **0.2.6 lints** | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings**, forwarded — `integrateddynamics-fluidreader/sdk-clippy-forwarded2.log` |
| **0.2.6 formatting** | `cargo fmt --check` | clean, forwarded (forwarded check first failed exit 1 with diffs; scoped-local `cargo fmt` for that exact step — the fmt-diffs precedent — then forwarded check clean) — `integrateddynamics-fluidreader/sdk-fmt-forwarded.log`, `sdk-fmt-local.log`, `sdk-fmt-forwarded3.log` |
| **0.2.6 reproducibility** | `rm -f Cargo.lock` before each build, `cmp` both | **byte-identical** (`d1bee106…5324`, 64,920 B) — `integrateddynamics-fluidreader/build5-forwarded.log`, `build6-forwarded.log` (both forwarded; builds 1–4 were the pre-`status`-drop and pre-README bytes) |
| **0.2.6 package check** | `cargo horizon-mod check integrateddynamics.hmod` | exit 0, forwarded: `integrateddynamics 0.2.6`, 64920 bytes, SHA-256 above — `integrateddynamics-fluidreader/sdk-check-forwarded3.log` |
| **0.2.6 fits** | `cargo horizon-mod fits … --build f1bb66f` | exit 0, `f1bb66f  fits`, scoped-local after forwarded exit 2 twice (`no SDK release` / nightly SDK missing, the fits2 precedent) — `integrateddynamics-fluidreader/sdk-fits-forwarded.log`, `sdk-fits-local6.log` |
| **0.2.6 launcher build** | `launcher-game.sh build integrateddynamics` | forwarded failed exit 127 (relative path) then exit 10 (remote ALSA/udev dev files missing) — the launcher127-10 precedent; scoped-local for that step (one retry after a concurrent native-build lock, exit 10) — `integrateddynamics-fluidreader/launcher-build-forwarded.log`, `launcher-build-forwarded2.log`, `launcher-build-local4.log` |
| **0.2.7 tests (energy battery)** | `cargo test` at `11cd443` | **43 passed**, 0 failed (35 runtime + 8 support), forwarded with `BUILD_LOCAL` unset — `integrateddynamics-energybattery/sdk-test-final-forwarded.log` (red: forwarded `sdk-test-red-forwarded.log`, E0599/E0433/E0425 ×30 exit 101) |
| **0.2.7 lints** | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings**, forwarded — `integrateddynamics-energybattery/sdk-clippy-forwarded2.log` (first attempt: one `question-mark` error, fixed to `?`) |
| **0.2.7 formatting** | `cargo fmt --check` | clean, forwarded (forwarded check first failed exit 1 with 5 diffs; those exact diffs applied and the scoped-local `cargo fmt` for that step ran clean, then forwarded check clean) — `integrateddynamics-energybattery/sdk-fmt-forwarded.log`, `sdk-fmt-local.log`, `sdk-fmt-forwarded2.log` |
| **0.2.7 reproducibility** | `rm -f Cargo.lock` before each build, `cmp` both | **byte-identical** (`26dc0d53…02b9505`, 76,413 B) — `integrateddynamics-energybattery/build1-forwarded.log`, `build2-forwarded.log` (both forwarded) |
| **0.2.7 package check** | `cargo horizon-mod check integrateddynamics.hmod` | exit 0, forwarded: `integrateddynamics 0.2.7`, 76413 bytes, SHA-256 above — `integrateddynamics-energybattery/sdk-check-forwarded.log` |
| **0.2.7 fits** | `cargo horizon-mod fits … --build f1bb66f` | exit 0, `f1bb66f  fits`, forwarded — `integrateddynamics-energybattery/sdk-fits-forwarded.log` |
| **0.2.7 launcher build** | `launcher-game.sh build integrateddynamics` | forwarded failed exit 127 (relative path) then exit 10 (remote ALSA/udev dev files missing) — the launcher127-10 precedent; scoped-local for that step: `native build nightly-2026-12-06-11cd443 on 11cd443: integrateddynamics 0.2.7` (`native-11cd443-7cc1afac157d`) — `integrateddynamics-energybattery/launcher-build-forwarded.log`, `launcher-build-forwarded2.log`, `launcher-build-local.log` |
| **0.2.8 tests (coal generator)** | `cargo test` at `11cd443` | **47 passed**, 0 failed (39 runtime + 8 support), forwarded with `BUILD_LOCAL` unset (port-cwd form; the `env -C` form failed exit 125 forwarded first, the slice-6 precedent) — `integrateddynamics-coalgenerator/sdk-test-forwarded3.log` (red: forwarded `sdk-test-red-forwarded.log`, E0433/E0425 ×27 exit 101; adopted from the predecessor session, re-run on the final bytes) |
| **0.2.8 lints** | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings**, forwarded — `integrateddynamics-coalgenerator/sdk-clippy-forwarded.log` |
| **0.2.8 formatting** | `cargo fmt --check` | clean, forwarded (forwarded check first failed exit 1 with diffs, `sdk-fmt-forwarded.log`; scoped-local `cargo fmt` for that exact step clean, `sdk-fmt-local.log`; forwarded check clean on the final bytes, `sdk-fmt-forwarded2.log`) |
| **0.2.8 reproducibility** | `rm -f Cargo.lock` before each build, `cmp` both | **byte-identical** (`d2d0d8af…18abc9b`, 84,776 B) — `integrateddynamics-coalgenerator/build1-forwarded.log`, `build2-forwarded.log` (both forwarded) |
| **0.2.8 package check** | `cargo horizon-mod check integrateddynamics.hmod` | exit 0, forwarded: `integrateddynamics 0.2.8`, 84776 bytes, SHA-256 above — `integrateddynamics-coalgenerator/sdk-check-forwarded.log` |
| **0.2.8 fits** | `cargo horizon-mod fits … --build f1bb66f` | exit 0, `f1bb66f  fits`, forwarded without the `HORIZON_SDK_BASE` override (with it, forwarded and scoped-local both failed exit 2 `no SDK release` — `sdk-fits-forwarded.log`, `sdk-fits-local.log`, `sdk-fits-forwarded2.log`) — `integrateddynamics-coalgenerator/sdk-fits-forwarded3.log` |
| **0.2.8 launcher build** | `launcher-game.sh build integrateddynamics` | forwarded failed exit 10 (remote ALSA/udev dev files missing; the launcher127-10 precedent) — scoped-local for that step: `native build nightly-2026-12-06-11cd443 on 11cd443: integrateddynamics 0.2.8` (`native-11cd443-4314efd59d46`) — `integrateddynamics-coalgenerator/launcher-build-forwarded.log`, `launcher-build-local.log` |
| **0.2.8 verify-package** | `verify-sdk-package.py integrateddynamics` | 1/1 verified, exit 0 (84776 B, 91 entries, 47 tests) — `integrateddynamics-coalgenerator/verify-package.log` |
| **0.2.9 recut proof** | manifest pin `11cd443`→`7ec3f5b` only, unchanged sources: build + `cargo test` forwarded at the new pin | **47 passed**, 0 failed — `integrateddynamics-capacityaspect/sdk-test-recut-forwarded.log` (first forwarded build exit 1 `calls.json: unknown asset kind`, `build-recut-forwarded.log`; pin-built tool local build exit 0, `build-recut-local2.log`, before the remote tool was rebuilt) |
| **0.2.9 tests (capacity)** | `cargo test` at `7ec3f5b` | **48 passed**, 0 failed (40 runtime + 8 support), forwarded with `BUILD_LOCAL` unset — `integrateddynamics-capacityaspect/sdk-test-final-forwarded.log` (red: forwarded `sdk-test-red-forwarded.log`, E0599/E0061 exit 101) |
| **0.2.9 lints** | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings**, forwarded — `integrateddynamics-capacityaspect/sdk-clippy-forwarded.log` |
| **0.2.9 formatting** | `cargo fmt --check` | clean, forwarded (forwarded check first failed exit 1 with diffs, `sdk-fmt-forwarded.log`; scoped-local `cargo fmt` for that exact step — local queue then 5/5 running, 9 waiting is recorded for the later test re-run, fmt itself was the logged-diff correction — then forwarded check clean, `sdk-fmt-forwarded2.log`) |
| **0.2.9 reproducibility** | `rm -f Cargo.lock` before each build, `cmp` builds 2 vs 3 | **byte-identical** (`9a0958bc…127c7`, 85,225 B) — `integrateddynamics-capacityaspect/build1-forwarded.log`, `build2-forwarded.log`, `build3-forwarded.log` (all forwarded with the rebuilt remote tool over bare PATH after the orchestrator's remote fix; the pre-fix forwarded failure is `build-recut-forwarded.log`) |
| **0.2.9 package check** | `cargo horizon-mod check integrateddynamics.hmod` | exit 0, forwarded: `integrateddynamics 0.2.9`, 85225 bytes, SHA-256 above — `integrateddynamics-capacityaspect/sdk-check-forwarded.log` |
| **0.2.9 fits** | `cargo horizon-mod fits … --build f1bb66f` and `--build 7ec3f5b` | exit 0, `f1bb66f  fits` and `7ec3f5b  made for`, both forwarded — `integrateddynamics-capacityaspect/sdk-fits-forwarded.log`, `sdk-fits-pin-forwarded.log` |
| **0.2.9 launcher build** | `launcher-game.sh build integrateddynamics` | forwarded failed exit 127 (relative path) then exit 7 (remote has no 7ec Nightly/Minecraft install); scoped-local with launcher 0.2.109 exit 10 (`calls.json: unknown asset kind "calls"` — 0.2.109 predates the asset, repin execution §4); scoped-local with the pin-built launcher (`HORIZON_LAUNCHER_OVERRIDE=launcher-pinbuilt-7ec3f5b`) exit 0 — `integrateddynamics-capacityaspect/launcher-build-forwarded.log`, `launcher-build-forwarded2.log`, `launcher-build-local.log`, `launcher-build-pinbuilt-local.log` (local queue at the pin-built step: 5/5 running, 18 waiting; launcher builds are the local-by-design category) |
| **0.2.9 verify-package** | `verify-sdk-package.py integrateddynamics` | 1/1 verified, exit 0 (85225 B, 91 entries) — `integrateddynamics-capacityaspect/verify-package.log` (re-run after the notes edit below) |
| **0.2.2 tests** | `cargo test` at `0a875da` | **24 passed**, 0 failed (16 runtime + 8 support) — `sdk-test.log` |
| **0.2.2 lints** | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** — `sdk-clippy.log` |
| **0.2.2 formatting** | `cargo fmt --check` | clean — `sdk-fmt.log` |
| **0.2.2 reproducibility** | `rm -f Cargo.lock` before each build, `cmp` both | **byte-identical** (`aba56130…b726d72f`) — `/tmp/opencode/id-0.2.2-a.hmod` vs `target/` |
| **0.2.2 package check** | `cargo horizon-mod check integrateddynamics.hmod` | exit 0, verbatim below — `sdk-check.log` |
| **0.2.2 fits, the pin** | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for` — `sdk-fits.log` |
| **0.2.2 fits, a different build** | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits` — `sdk-fits-different-build.log` |
| runtime only, **before the glue** (migration) | `cargo test` on the crate that had only `pub mod runtime;` | **12 passed**, 0 failed — `sdk-test-runtime-only.log` |
| runtime byte-identical (migration gate, 0.2.0) | `sha256sum` + `cmp` against `mixins/integrateddynamics/runtime.rs` | `91de3aa0…bdd692`, `BYTE-IDENTICAL` |
| tests at 0.2.0 | `cargo test` | **18 passed**, 0 failed (12 runtime + 6 state-parser) — `sdk-test.log` (0.2.0 run) |
| package at 0.2.0 | `cargo horizon-mod build` | `target/horizon-mod/integrateddynamics.hmod` — `sdk-build.log` |
| reproducibility at 0.2.0 | build twice, `sha256sum` both | **both `4723b651…a7c72`** — `sdk-build-repro.log` |
| fits at 0.2.0 | `cargo horizon-mod fits … --build nightly` | exit 0, `0b14f8a  made for` — `sdk-fits.log` (0.2.0 run) |

`check` (0.2.2), verbatim:

```
integrateddynamics 0.2.2 (native-mod, format native-1/0a875da91dbb0fdcb7ba8c42c11341aa229af51a/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  46457 bytes, SHA-256 cad631ca4d603c163bd13d2bcbb8618f85170979942202206ed06ddcac4b9262, unsigned
  native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
```

`fits`, verbatim (0.2.2):

```
$ cargo horizon-mod fits integrateddynamics.hmod --build 0a875da
Integrated Dynamics:
0a875da  made for

$ cargo horizon-mod fits integrateddynamics.hmod --build 0b14f8a
Integrated Dynamics:
0b14f8a  fits
```

The 12 runtime tests include the 0.1.0 review repair's two guards
(`a_sparse_line_keeps_its_whole_cable_budget`, `a_block_that_is_not_a_cable_starts_no_network`),
so the migrated file carried that fix too; slice 2 extends the same module with
the World Reader's rules (16 runtime tests, 8 support tests).

### The deliverable (one file)

`ports/integrateddynamics/integrateddynamics.hmod` is **the** deliverable:

- **46,457 B**, SHA-256
  `cad631ca4d603c163bd13d2bcbb8618f85170979942202206ed06ddcac4b9262`,
  **46 entries**: `horizon-mod.toml` (0.2.2), `Cargo.toml`, `LICENSE`,
  `LICENSE-NOTICE.md`, `README.md`, `src/lib.rs`, `src/runtime.rs`,
  `src/support.rs`, `uses.json`, and the 36 carried content files under
  `assets/integrateddynamics/` and `data/` (including the World Reader's item,
  models, textures and block definition).
- no `Cargo.lock` inside (a lock would change the sha and pin newer crates than
  the SDK's own).
- `cargo horizon-mod check` accepts it at `0a875da`, and `fits` accepts it against
  the different build `0b14f8a`.

**0.2.3 deliverable:** `ports/integrateddynamics/integrateddynamics.hmod`,
**55,382 B**, SHA-256
`3f618cb5a6b641c3a2477833ecedba738efa6e6b5010919db6f517e74b6a28ed`,
**59 entries** (the 46 of 0.2.2 plus the Variable Store block/item, the
Variable Card item, their models/textures and the store loot table), no
`Cargo.lock` inside, built twice byte-identical at `11cd443`.

**0.2.4 deliverable:** `ports/integrateddynamics/integrateddynamics.hmod`,
**56,323 B**, SHA-256
`a9347081c0e85791d1ff0ae337865e3b3cc720eece9445c27388cda883095cc1`,
**59 entries** (the 0.2.3 trees plus the `long` typed value in the store and
the updated README), no `Cargo.lock` inside, built twice byte-identical
forwarded at `11cd443`.

**0.2.5 deliverable:** `ports/integrateddynamics/integrateddynamics.hmod`,
**61,544 B**, SHA-256
`2de8a6082aea2776ac5b5572a5ec52b1a4b72fd6e52d0ba91584315818f66288`,
**65 entries** (the 0.2.4 trees plus the Inventory Reader item, its block and
item models, its two carried textures and the `inventory_reader` cable part
value), no `Cargo.lock` inside, built twice byte-identical forwarded at
`11cd443`.

**0.2.6 deliverable:** `ports/integrateddynamics/integrateddynamics.hmod`,
**64,920 B**, SHA-256
`d1bee106a739a2abf8f9fc2d47e33a6f8c477ad3f8ab8acfe16ad81d74ab5324`,
**70 entries** (the 0.2.5 trees plus the Fluid Reader item, its block and
item models, its two carried textures and the `fluid_reader` cable part
value, minus the writer-active model the dropped `status` state no longer
selects), no `Cargo.lock` inside, built twice byte-identical forwarded at
`11cd443`.

**0.2.7 deliverable:** `ports/integrateddynamics/integrateddynamics.hmod`,
**76,413 B**, SHA-256
`26dc0d5320a19312ea3336bb7b3b0709c0743e7522196f7c0d0facacb02b9505`,
**84 entries** (the 0.2.6 trees plus the Energy Battery block, its block and
item models, its three carried textures and loot table, and the Machine
Reader item with its block/item models and two carried textures; the cable
blockstate enum is unchanged — the Machine Reader is the saved-flag part),
no `Cargo.lock` inside, built twice byte-identical forwarded at `11cd443`.

**0.2.8 deliverable:** `ports/integrateddynamics/integrateddynamics.hmod`,
**84,776 B**, SHA-256
`d2d0d8af3724f11ab08d710c0fbbaeb6ba0d9c88c9f6c53a56c983c5e18abc9b`,
**91 entries** (the 0.2.7 trees plus the Coal Generator block, its block and
item models, its two carried textures, block definition and loot table; the
cable blockstate enum is unchanged), no `Cargo.lock` inside, built twice
byte-identical forwarded at `11cd443`.

**0.2.9 deliverable:** `ports/integrateddynamics/integrateddynamics.hmod`,
**85,225 B**, SHA-256
`9a0958bcfbc1774371678fe3c1ea9b5e3e261155bb0d11a046f15b049dd127c7`,
**91 entries** (the 0.2.8 trees at the recut `7ec3f5b` pin plus the Machine
Reader `capacity` aspect in `src/runtime.rs`/`src/support.rs`; no content
files change), no `Cargo.lock` inside, built byte-identical forwarded at
`7ec3f5b`.

### The in-game ladder

`ports/tools/launcher-game.sh build integrateddynamics` (Nightly `0a875da`,
launcher 0.2.92) then the three legs, each in a build slot. Logs under
`ports/_shared/evidence/integrateddynamics-e2e/`:

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-worldreader.log` | **PASS** + `EXIT:0`: A–G (redstone) and H–P (World Reader) |
| control: the same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-worldreader-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` (the ids and the command are unknown, so the leg is not vacuous) |
| selftest: `SELFTEST=1` (phase H demands 14; the World Reader gives 15) | `e2e-worldreader-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14` + `EXIT:1` |
| `check-e2e-logs.py integrateddynamics-e2e --strict` | — | `logs=5 ok=5 missing-exit=0 bad-exit=0`, exit 0 |

Fresh legs on the recut 0.2.3 bytes (`11cd443` launcher game, logs in
`repin-11cd443/`):

| Leg | Log | Result |
|---|---|---|
| package leg | `repin-11cd443/e2e-default.log` | **PASS** + `EXIT:0`: A–G (redstone), Q–S (typed store: card click `integer:0`, integer 7 exact through the network with probe 7, 42 exact with channel clamped 15, boolean true/false exact, -5 exact, two refusals), H–P (World Reader six aspects) |
| selftest: `SELFTEST=T` (phase Q demands `integer:8`; the store holds 7) | `repin-11cd443/e2e-selftest.log` | **FAIL** `Q: the stored variable is integer:7, expected integer:8` + `EXIT:1` |
| control: the same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `repin-11cd443/e2e-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| `check-e2e-logs.py integrateddynamics --strict` | — | `logs=11 ok=11`, exit 0 (the two pre-reconcile one-line logs gained their true `EXIT:1` — they exited 1 at the missing-client check before any EXIT trap existed; the canonical `integrateddynamics-e2e/` logs are untouched and also pass strict) |
| `check-slice.py integrateddynamics --strict` | — | `ok`, exit 0 |

Fresh legs on the 0.2.4 bytes (`11cd443` launcher game, logs in
`integrateddynamics-longvalue/`, copies as `e2e-longvalue-*.log` in
`repin-11cd443/`):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-longvalue-default.log` | **PASS** + `EXIT:0`: A–G (redstone), Q–S (typed store), T (long: `3000000000` exact with channel/probe clamped 15, i64-max exact, `-3000000000` exact with channel 0, overflow refused with the stored value unchanged), H–P (World Reader six aspects) — same run |
| selftest: `SELFTEST=L` (phase T demands `long:2999999999`; the store holds 3000000000) | `e2e-longvalue-selftest.log` | **FAIL** `T (exact long): the stored variable is long:3000000000, expected long:2999999999` + `EXIT:1` |
| control: the same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-longvalue-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempt (scoped-local followed, launcher env) | `integrateddynamics-longvalue/e2e-forwarded.log` | `missing horizon-client` + `EXIT:1` (remote has no launcher game for this port), then the local legs above passed |
| `check-e2e-logs.py integrateddynamics --strict` | — | `logs=14 ok=14`, exit 0 (the two pre-reconcile one-line logs carry their recorded `EXIT:1` again; the canonical `integrateddynamics-e2e/` logs are untouched and also strict-green, 5 ok) |
| `check-slice.py integrateddynamics --strict` | — | `ok`, exit 0 |

Fresh legs on the 0.2.5 bytes (`11cd443` launcher game, logs in
`integrateddynamics-inventoryreader/`, copies as `e2e-inventoryreader-*.log`
in `repin-11cd443/`; canonical `integrateddynamics-e2e/` logs hash-checked
unchanged before and after every forwarded step):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-inventoryreader-default.log` | **PASS** + `EXIT:0`: A–G (redstone), Q–S (typed store), T (long), U (inventory: empty `count:0` differential, 7 items exact with cable/probe 7, 25 items exact `count:25` with channel/probe clamped 15, cleared `count:0`, aspect `count` accepted, `slots` refused; U2 right-click placement), H–P (World Reader six aspects) — same run |
| selftest: `SELFTEST=I` (phase U demands 8; the chest holds 7) | `e2e-inventoryreader-selftest.log` | **FAIL** `U (7 items channel): the cable's value is 7, expected 8` + `EXIT:1` |
| control: the same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-inventoryreader-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempts (scoped-local followed, launcher env) | `integrateddynamics-inventoryreader/e2e-forwarded.log`, `e2e-forwarded2.log` | exit 127 (relative path from the remote port cwd), then `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |

Fresh legs on the 0.2.6 bytes (`11cd443` launcher game, logs in
`integrateddynamics-fluidreader/`, copies as `e2e-fluidreader-*.log` in
`repin-11cd443/`; canonical `integrateddynamics-e2e/` logs hash-checked
unchanged before and after every forwarded step — the forwarded pulls
reverted the two pre-reconcile one-line logs and `sdk-test.log` repeatedly,
restored verbatim each time from the slice's backups, gates re-run after
each restore, see the slice report):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-fluidreader-default.log` | **PASS** + `EXIT:0`: A–G (redstone), Q–S (typed store), T (long), U (inventory), V (fluid: empty `amount:0` differential with probe 0, level 1 exact `amount:333` with channel/probe clamped 15, level 3 exact `amount:1000` clamped 15, emptied `amount:0`, aspect `amount` accepted, `totalamount` refused; V2 right-click placement), H–P (World Reader six aspects) — same run |
| selftest: `SELFTEST=F` (phase V demands 334; the cauldron holds 333) | `e2e-fluidreader-selftest.log` | **FAIL** `V (level 1 exact): the exact fluid amount is 333, expected 334` + `EXIT:1` |
| control: the same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-fluidreader-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempt (scoped-local followed, launcher env) | `integrateddynamics-fluidreader/e2e-forwarded.log` | `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |

Fresh legs on the 0.2.7 bytes (`11cd443` launcher game, logs in
`integrateddynamics-energybattery/`, copies as `e2e-energybattery-*.log` in
`repin-11cd443/`; the forwarded-pull hazard was checked before and after every
forwarded step this slice — no strike beyond the protocol itself, and the
canonical `sdk-test.log` now carries this slice's 43-test forwarded log):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-energybattery-default.log` | **PASS** + `EXIT:0`: A–G (redstone), Q–S (typed store), T (long), U (inventory), V (fluid), W (energy: empty battery `energies east=amount:0` differential with probe 0, charged `amount:500000` exact with channel/probe clamped 15, over-charge clamped to the 1,000,000 capacity, aspect `amount` accepted, `capacity` refused, battery refusals with the charge unchanged; W2 right-click placement `west=machine_reader`), H–P (World Reader six aspects) — same run |
| selftest: `SELFTEST=E` (phase W demands 500001; the battery holds 500000) | `e2e-energybattery-selftest.log` | **FAIL** `W (charged battery): the battery holds 500000, expected 500001` + `EXIT:1` |
| control: the same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-energybattery-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempt (scoped-local followed, launcher env) | `integrateddynamics-energybattery/e2e-forwarded.log` | `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |

Fresh legs on the 0.2.8 bytes (`11cd443` launcher game, logs in
`integrateddynamics-coalgenerator/`, copies as `e2e-coalgenerator-*.log` in
`repin-11cd443/`; the forwarded-pull hazard protocol held — backups taken
before every forwarded pull, `restore-hazard.sh` + hash-check + both gates
re-run after each, and the canonical `sdk-test.log` now carries this slice's
47-test forwarded log with `backup-sdk-test.log` and `baseline-hashes.txt`
updated to its sha):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-default.log` | **PASS** + `EXIT:0`: A–G (redstone), Q–S (typed store), T (long), U (inventory), V (fluid), W (energy battery), X (coal generator: unfuelled `energies east=amount:0` differential with probe 0, fuel parsed `fuel 1`, mid-burn `energy 900 burning 45/1600` = 20 x 45, one coal burned out to exact `amount:32000` with channel/probe clamped 15, still 32000 after ticks and after the fuel refusals; X2 right-click coal `fuel 1` then `energy 660 burning 33/1600`), H–P (World Reader six aspects) — same run |
| selftest: `SELFTEST=C` (phase X demands 32020; one coal generates 32000) | `e2e-selftest.log` | **FAIL** `X (generated exact): the exact stored energy is 32000, expected 32020` + `EXIT:1` |
| control: the same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempt (scoped-local followed, launcher env) | `integrateddynamics-coalgenerator/e2e-forwarded.log` | `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |

Fresh legs on the 0.2.9 bytes (`7ec3f5b` pin-built-launcher game, logs in
`integrateddynamics-capacityaspect/`, copies as `e2e-capacityaspect-*.log` in
`repin-11cd443/`; the forwarded-pull hazard protocol held — backups before
every forwarded pull, `restore-hazard.sh` + hash-check + both gates after
each, and the canonical `sdk-test.log` now carries this slice's 48-test
forwarded log with `backup-sdk-test.log` and `baseline-hashes.txt` updated
to its sha):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-default.log` | **PASS** + `EXIT:0`: A–G (redstone), Q–S (typed store), T (long), U (inventory), V (fluid), W (energy battery + `capacity:1000000` exact with channel/probe 15, amount exact after reselect, `fillratio` refused), X (coal generator + `capacity:32000` exact, amount exact after reselect), X2, H–P (World Reader six aspects) — same run |
| selftest: `SELFTEST=K` (phase W demands capacity 1000001) | `e2e-selftest-k.log` | **FAIL** `W (battery capacity exact): the exact energy capacity is 1000000, expected 1000001` + `EXIT:1` |
| selftest: `SELFTEST=J` (phase X demands capacity 32001) | `e2e-selftest-j.log` | **FAIL** `X (generator capacity exact): the exact energy capacity is 32000, expected 32001` + `EXIT:1` |
| control: same Nightly **without** the package (shared pair local, and `GAME=$CONTROL_GAME`) | `e2e-control-local.log`, `e2e-control-launcherenv.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` (both) |
| forwarded e2e attempts | `e2e-forwarded.log`, `e2e-forwarded2.log`, `e2e-control.log` | exit 127 (relative path), then `missing horizon-client` + `EXIT:1`, then far-side stale resources `EXIT:3` — the local legs above passed |

Fresh legs on the 0.2.10 bytes (`7ec3f5b` pin-built-launcher game, logs in
`integrateddynamics-energybooleans/` as `finish-e2e-*.log`; the
forwarded-pull hazard protocol held — backups before every forwarded pull,
`restore-hazard.sh` + hash-check + gates after each, and the canonical
`sdk-test.log` now carries this slice's 49-test forwarded log with
`backup-sdk-test.log` and `baseline-hashes.txt` updated to its sha):

| Leg | Log | Result |
|---|---|---|
| package leg | `finish-e2e-default.log` | **PASS** + `EXIT:0`: A–G (redstone), Q–S (typed store), T (long), U (inventory), V (fluid), W (energy battery + capacity + booleans: empty `isempty:15`/`isfull:0`/`isnonempty:0`, full 1,000,000 `isfull:15`/`isempty:0`/`isnonempty:15`), X (generator capacity + boolean trio at 32,000), X2, H–P (World Reader six aspects) — same run |
| selftest: `SELFTEST=B` (phase W demands isempty channel 14) | `finish-e2e-selftest-b.log` | **FAIL** `W (empty isempty channel): the cable's value is 15, expected 14` + `EXIT:1` |
| selftest: `SELFTEST=D` (phase W demands isfull channel 14) | `finish-e2e-selftest-d.log` | **FAIL** `W (full isfull channel): the cable's value is 15, expected 14` + `EXIT:1` |
| control: same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `finish-e2e-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempt | `finish-e2e-forwarded.log` | `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |
| predecessor default leg (superseded) | `e2e-default.log` | **FAIL** `W: the aspect command did not report amount: no reply` + `EXIT:1` — harness no-op reselect bug (see slice 10); the empty-battery booleans in it already passed exact |

Fresh legs on the 0.2.11 bytes (`7ec3f5b` pin-built-launcher game, logs in
`integrateddynamics-fillratio/`, copies as `e2e-fillratio-*.log` in
`evidence/integrateddynamics/`; the forwarded-pull hazard protocol held —
backups before every forwarded pull, `restore-hazard.sh` + hash-check +
gates after each, and the canonical `sdk-test.log` now carries this slice's
50-test forwarded log with the backup and baseline updated to its sha):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-fillratio-default.log` | **PASS** + `EXIT:0`: A–G, Q–S, T, U/U2, V/V2, W (battery fillratio `0.5` at 500,000 channel 8, `0` empty, `1` full; capacity, amount and booleans exact; `caninsert` refused), X (generator fillratio `1` at 32,000), X2, H–P — same run |
| selftest: `SELFTEST=R` (demands ratio 0.6) | `e2e-fillratio-selftest-r.log` | **FAIL** `W (half fillratio exact): the exact fillratio is 0.5, expected 0.6` + `EXIT:1` |
| selftests: `SELFTEST=B` / `SELFTEST=D` | `e2e-fillratio-selftest-b.log`, `e2e-fillratio-selftest-d.log` | **FAIL** `the cable's value is 15, expected 14` + `EXIT:1` (both) |
| control: same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-fillratio-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempt | `e2e-fillratio-forwarded.log` | `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |

Fresh legs on the 0.2.12 bytes (`7ec3f5b` pin-built-launcher game, logs in
`integrateddynamics-fluidaspects/`, copies as `e2e-fluidaspects-*.log` in
`evidence/integrateddynamics/`; the forwarded-pull hazard protocol held —
backups before every forwarded pull, `restore-hazard.sh` + hash-check +
gates after each, and the canonical `sdk-test.log` now carries this slice's
51-test forwarded log with the backup and baseline updated to its sha):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-fluidaspects-default.log` | **PASS** + `EXIT:0`: A–G, Q–S, T, U/U2, V (fluid aspects: `capacity:1000`, `fillratio:0.333`/`1`/`0`, booleans exact), V2, W/W2, X/X2, H–P — same run |
| selftest: `SELFTEST=G` (demands ratio 0.334) | `e2e-fluidaspects-selftest-g.log` | **FAIL** `V (level 1 fillratio exact): the exact fluid fillratio is 0.333, expected 0.334` + `EXIT:1` |
| control: same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-fluidaspects-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempt | `e2e-fluidaspects-forwarded.log` | `missing horizon-client` + `EXIT:1` — the e2e-client precedent; the local legs above passed |

Fresh legs on the 0.2.13 bytes (`7ec3f5b` pin-built-launcher game, logs in
`integrateddynamics-inventoryaspects/`, copies as `e2e-inventoryaspects-*.log`
in `evidence/integrateddynamics/`; the forwarded-pull hazard protocol held —
backups before every forwarded pull, `restore-hazard.sh` + hash-check +
gates after each, and the canonical `sdk-test.log` now carries this slice's
52-test forwarded log with the backup and baseline updated to its sha):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-inventoryaspects-default.log` | **PASS** + `EXIT:0`: A–G, Q–S, T, U (inventory aspects: `slots:27`, `slotsfilled` 0/1/2/27, booleans exact, `fillratio:0.037037037037037035`), U2, V/V2, W/W2, X/X2, H–P — same run |
| selftest: `SELFTEST=N` (demands empty channel 14) | `e2e-inventoryaspects-selftest-n.log` | **FAIL** `U (empty boolean channel): the cable's value is 15, expected 14` + `EXIT:1` |
| selftest: `SELFTEST=I` (demands count channel 8) | `e2e-inventoryaspects-selftest-i.log` | **FAIL** `U (7 items channel): the cable's value is 7, expected 8` + `EXIT:1` |
| control: same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-inventoryaspects-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempts | `e2e-inventoryaspects-forwarded.log`, `e2e-inventoryaspects-control-forwarded.log` | `missing horizon-client` + `EXIT:1` (each leg attempted forwarded first) — the local legs above passed |

Fresh legs on the 0.2.14 bytes (`7ec3f5b` pin-built-launcher game, logs in
`integrateddynamics-menril/`, copies as `e2e-menril-*.log` in
`evidence/integrateddynamics/`; the forwarded-pull hazard protocol held —
backups before every forwarded pull, `restore-hazard.sh` + hash-check +
gates after each, and the canonical `sdk-test.log` now carries this slice's
53-test forwarded log with the backup and baseline updated to its sha):

| Leg | Log | Result |
|---|---|---|
| package leg | `e2e-menril-default.log` | **PASS** + `EXIT:0`: A–G, Q–S, T, U/U2, V/V2, W/W2, X/X2, Y (chunk held x1, block placed/read back/broken, sapling refused), H–P — same run |
| selftest: `SELFTEST=M` (demands chunk count 2) | `e2e-menril-selftest-m.log` | **FAIL** `Y: held crystalized menril chunks are 1, expected 2` + `EXIT:1` |
| control: same Nightly **without** the package (`GAME=$CONTROL_GAME`) | `e2e-menril-control.log` | **FAIL** `no /integrateddynamics info reply` + `EXIT:1` |
| forwarded e2e attempts | `e2e-menril-forwarded.log`, `e2e-menril-control-forwarded.log` (plus `e2e-selftest-m-forwarded.log` in the slice dir) | `missing horizon-client` + `EXIT:1` (each leg attempted forwarded first) — the local legs above passed |

Fresh legs on the 0.2.15 bytes: hosted Tier G run **49532121290** on branch
`test/github-actions-integrateddynamics` (released launcher 0.2.110
native-build direct; ladder 2m7s + e2e 17m28s) — **PASS** + `EXIT:0` with
inverted SELFTEST=1 `EXIT:1`, logs mirrored as `e2e-squeezer-*.log` in
`evidence/integrateddynamics/` (raw artifacts in
`evidence/integrateddynamics-squeezer/gh-run-49532121290/`). Local runs
proved the Z core assertions (resin 1000 exact) but full local runs failed
at pre-existing click legs from client-body aim/teleport desync under
campaign load (see slice 15 deviations); local launcher env was then
removed by the GH-primary ruling.

Fresh legs on the 0.2.16 bytes: hosted Tier G run **49546439670** (branch
`test/github-actions-integrateddynamics`, released launcher 0.2.110
native-build direct) — **PASS** + `EXIT:0`, inverted SELFTEST=1 `EXIT:1`,
logs mirrored as `e2e-dryingbasin-*.log`; the preceding run 49542917746
already passed e2e and failed only the hosted fmt check (fixed). No
local legs this slice (local launcher env removed; GH-primary).

Fresh legs on the 0.2.17 bytes: hosted Tier G run **49562987180**
(branch `test/github-actions-integrateddynamics` @ a8a9d88, released
launcher 0.2.110 native-build direct) — **PASS** + `EXIT:0`, inverted
SELFTEST=1 `EXIT:1`, logs mirrored as `e2e-typedvalues-*.log`. The first
hosted attempt (49557792424) passed e2e and failed only fmt. No local
legs (GH-primary; local launcher env removed).

Fresh legs on the 0.2.18 bytes: hosted Tier G run **49577608599**
(branch `test/github-actions-integrateddynamics` @ 2890cd3,
`ROUTE_DECISION backend=github kind=full`) — **PASS** + `EXIT:0`,
inverted SELFTEST=1 `EXIT:1`, logs mirrored as `e2e-readerbooleans-*.log`.
Preceding runs 49568453833 (red: fmt + missing variants) and 49573117608
(e2e PASS, fmt red) are recorded in the slice report.

Fresh legs on the 0.2.19 bytes: hosted Tier G run **49598941384**
(`ROUTE_DECISION backend=github kind=full`) — **PASS** + `EXIT:0`,
inverted SELFTEST=1 `EXIT:1`, logs
mirrored as `e2e-squeezers-*.log`. Package built locally twice
(byte-identical sha `6fd9ffd5…`, 125373 B) and deployed to the port root;
`verify-sdk-package` exit 0.

Harness facts this leg taught (kept for the next slice):

- After ~100 legs the client body can stop following teleports/goto at
  late script phases (aim origin frozen at the arena spot; empty-subject
  teleport chat lines). Isolated probes with the same forms work. Prefer
  operator-command placement for late legs; right-click proofs belong
  early (G/U2/V2/W2/X2 pattern).

- `ctl break` needs the player within reach of the target block: teleport
  adjacent first (the Y leg's first attempt failed at 6+ blocks).

- Re-selecting an already-selected aspect is a same-value block-entity merge,
  which the pin answers `Ok(false)` (no change): the product replies "the
  aspect could not be set" instead of reporting the aspect. The e2e must never
  re-select the current aspect (slice 10 removed the W and X reselects); a
  selection step must always change the aspect first.

- `ctl messages` lists chat **newest first**; `grep -m1`/`head -1` is the reply
  just produced, a `tail -1` picks an older phase's line (the first red here was
  that bug, not the mod: phase B read phase A's `value 15`).
- `Level.isRaining` is a smoothed **rain level above 0.2**, and `isThundering` a
  thunder level above 0.9; `/weather` only sets the target, so the levels move
  0.01/tick (about 20 and 90 ticks), and the rain/thunder darkening stays in
  `sky_darken` until they fall (`isday` reads it). The scenario waits 60 ticks
  after rain and 140 after clear/thunder.
- The Overworld chamber is roofed so the light aspect has a clean 15→0
  differential; `difficulty peaceful` keeps the dark chamber empty at midnight.
- A chest's contents are set in the harness with
  `item replace block X Y Z container.N with <item> <count>` (and cleared with
  `with minecraft:air`); the Inventory Reader then reads the same totals
  through its `ITEMS` capability, slot by slot.

## Known gaps

The slice boundary and gaps above stand (variable system, the remaining parts, the
machines beyond the Energy Battery minimum, the screens, the menril chain beyond the
chunk, the multipart renderer, per-face channels). Recorded for this migration and slice 2:

- the writer emits **weak** power only (`direct = false`, upstream's aspect
  default); a strong answer is not carried;
- the network is recomputed at `level_tick_post` from the cables that ticked,
  bounded to 1,024 cables; there is no incremental network graph;
- a cable with no reader or writer still re-evaluates every tick (one integer
  channel per network — the maximum reader level);
- part placement is `use_item_on` on a cable face with the part item (upstream's
  screen/card layer is out of slice), and the harness commands
  `/integrateddynamics info|part|aspect|probe` stand in for the GUI;
- a World Reader's aspect lives in the cable's saved compound (`aspect_<face>`);
  a placed part defaults to `light` because the selecting screen is gap 3, and the
  command is operator-only;
- the World Reader carries the six aspects that fit a redstone level plus
  `time`/`totaltime` as long typed values the network carries into a touching
  Variable Store (slice 34); the remaining six (`raincountdown`, `ticktime`,
  `daytime`, `tps`, `name`, `players`) stand `blocked(typed-value: value-types)`
  for the aspects whose types the store does not carry;
- the Variable Store holds one integer, boolean, long, string or list value
  (slices 3–4, 25–26), written by the operator command (the logic programmer is
  `blocked(typed-value: logic-programmer)`; double/NBT/operators stay
  `blocked(typed-value: value-types)`);
  a store touching a cable feeds the network channel, but parts still share the
  one strongest-reading channel — no per-part variable binding yet;
- the channel mirror is per level and dropped on `level_unload`; a cable that
  never ticked answers 0 until its first `level_tick_post`;
- `/integrateddynamics part|aspect` refuse a dimension other than the one in
  place (the write helpers act there);
- the cable no longer carries a `status` blockstate (slice 6): six part values
  on six faces with `status` was 93,312 states, over the pin's 65,536-state
  block limit, so the writer's model is always its inactive texture; the
  status remains exact in the `info` readout;
- the Machine Reader has no `part_<face>` blockstate value (slice 7): a
  seventh value is 117,649 states, over the same limit, so the part lives in
  the cable's saved compound (`machine_<face>`) and shows no model on the
  cable; its placed part, aspect and exact readout are all in `info`;
- the Coal Generator accumulates its generated FE in a declared 32,000 FE
  buffer (slice 8) where upstream stores 0 and pushes 20 FE/tick to its
  network or neighbours: no push, no network element, coal-only fuel by
  click or the operator `fuel` command, no GUI screen and no `facing`/`lit`
  states (the block is 1 state); its recipe is not carried (no crafting
  assertion surface in this harness);
- the Entity Reader carries `itemframerotation` only (slice 31): the part lives in
  the cable's saved compound (`entity_<face>`) and shows no model on the cable, its
  list/object/itemstack aspects stay `blocked(typed-value: value-types)`, and its
  frame registry is fed by `entity_join_level` - a frame that never joined a loaded
  level reads as an empty cell (0);
- the Audio Reader carries one integer aspect per note-block instrument (slice 40):
  the part lives in the cable's saved compound (`audio_<face>`) and shows no model
  on the cable; a play is remembered until evicted (upstream forgets it after one
  server tick - the recorded deviation), the range is the fixed aspect default 64
  (no screen to change it), and a dimension is matched by its level id where
  upstream compares dimension types;
- the Audio Writer plays notes (slice 49): its aspect is the note-block
  instrument, the note is the cable's one integer channel (0..15, so notes
  above 15 are unreachable), volume is fixed at 3, and it records into the
  port's own Audio Reader memory - the pin's `note_block_play` is game-fired
  only, so no other mod hears the play (the gate's exact symbol). The string
  `sound`/`text` aspects are not carried (per-part typed channels, gap 8);
- the Network Reader carries the `cables` aspect (slice 41): the part lives in the
  cable's saved compound (`network_<face>`) and shows no model on the cable; the
  read is the connected cable count (upstream's `elementcount` over
  `INetworkElement`s - a cable is this port's only element), capped at the same
  1024 cables as the network walk; the energy aspects and `value`/`variablebyid`
  are not ported (no network energy storage, no variable system);
- `src/support.rs` carries 9 tests (the state-string parser, the cell budget, the
  chunk guard, the frame compound); the rest of the glue is exercised in game (the e2e).

## Changelog for the resubmission

> Version 0.2.22 adds slice 22, the crystalized menril variants: the block's
> slab and stairs, the brick block, its slab and stairs - declared on the
> already-proven oak-slab, oak-stairs and stone templates with their carried
> jar blockstates, models, brick texture, lang, self-drop loot and crafting
> recipes. All five place and read back exact in game (slabs type=bottom,
> stairs half=bottom), proven hosted (Tier G run 49773512043) in the same run
> as every earlier leg, with the inverted SELFTEST leg failing as required.
> The jar's stonecutting recipes are not carried (no stonecutting precedent or
> assertion surface in this port); the chorus family is not attempted.
> Version 0.2.20 adds slice 20, the menril tree minimum: a menril sapling
> on soil advances its stage on a random tick and then grows the minimum
> menril tree - twenty-four logs (stump cross, base trunk, wider crosses)
> under seventy-six leaves - on the pin's `random_tick` hook, while a
> sapling on stone stays ungrown. Natural worldgen generation stays
> blocked(no-configured-feature-declaration). Proven hosted (Tier G run
> 49632903658) on the 0.2.20 bytes in the same run as every earlier leg.
> Version 0.2.19 adds slice 19, the mechanical squeezer and drying basin:
> both spare machines run on a declared 100000 FE buffer at 80 FE/tick -
> fifteen powered ticks squeeze one menril log into 1000 mB of resin plus
> two chunks, and dry 1000 mB of resin into one crystalized block, with
> the spent energy (5000 to 3800 FE) read back exact. Proven hosted
> (Tier G run 49598941384) on the 0.2.19 bytes in the same run as every
> earlier leg. Version 0.2.18 adds slice 18, the Machine Reader role
> booleans
> `applicable`, `caninsert` and `canextract` (simulated 1-FE probes: an
> empty battery reads caninsert 15 / canextract 0, a full one the
> reverse). `isreceiver` and `isprovider` stay refused - the pin handler
> exposes no amount-independent can-receive/can-extract flag. Proven
> hosted (Tier G run 49577608599) on the 0.2.18 bytes in the same run as
> every earlier leg. Version 0.2.17 adds slice 17, the typed-value
> transformer minimum
> (gap 8): applying an operator (`increment`, `decrement`, `not`) to a
> Variable Store's typed value writes the transformed value to a second
> store, read back exact at both ends (for example `integer:7` becomes
> `integer:8`), with wrong-type and unknown-operator applications refused
> by name. The programmer GUI and transformer slot items stand blocked
> per the gate (no screen surface / no part variable slots at this pin).
> Proven hosted (Tier G run 49562987180) on the 0.2.17 bytes in the same
> run as every earlier leg. Version 0.2.16 adds slice 16, the Drying Basin
> minimum (gap 6): pouring
> 1000 mB of menril resin into the basin and ticking 150 ticks drains the
> tank and yields one crystalized menril block (read back exact through
> the info line and a facing Fluid Reader), closing the menril production
> chain. Proven hosted (Tier G run 49546439670, all jobs green) on the
> 0.2.16 bytes in the same run as every earlier leg. Version 0.2.15 adds
> slice 15, the Squeezer minimum (gap 6): a menril log
> block and a squeezer whose declared 1000 mB tank fills with exactly
> 1000 mB of menril resin per log squeezed (read back exact through a
> facing Fluid Reader, empty-tank differential first), with the resin
> fluid declared to the pin. Proven hosted (Tier G run 49532121290, both
> jobs green) on the 0.2.15 bytes in the same run as every earlier leg;
> the inverted SELFTEST leg fails as required. Version 0.2.14 adds slice
> 14, the menril chain minimum (gap 5): the
> crystalized menril block as declared content (placed, read back and
> broken in game, with its self-drop loot table) joining the crystalized
> menril chunk carried since 0.2.0, plus both crafting cycle recipes
> (nine chunks shaped into the block and back). The tree, resin fluid and
> the squeezer/drying-basin production route stand blocked per part in the
> notes (worldgen and gap 6 machines). Proven in game on the 0.2.14 bytes
> in the same run as every earlier leg (game built with the pin-built
> launcher); SELFTEST=M inverts the held-chunk count and fails naming the
> observed value. Version 0.2.13 adds slice 13, the Inventory Reader's
> remaining aspects
> (`slots`, `slotsfilled`, `full`, `empty`, `nonempty`, `applicable` and
> `fillratio` beside slice 5's `count`): facing a 27-slot chest the info
> readout reports exact `slots:27`, `slotsfilled` counts, the booleans at
> 15/0 (empty chest `empty:15`, all-filled `full:15`) and the fillratio
> quotient (for example 0.037037037037037035 at one filled slot). All three
> readers' integer, boolean and double families are now complete at this
> pin. Proven in game on the 0.2.13 bytes in the same run as every earlier
> leg (game built with the pin-built launcher while launcher 0.2.109
> refuses the new SDK index); SELFTEST=N and SELFTEST=I invert the two
> parsed channels and fail naming the observed values. Version 0.2.12 adds
> slice 12, the Fluid Reader's remaining aspects
> (`totalamount`, `capacity`, `totalcapacity`, `tanks`, `full`, `empty`,
> `nonempty`, `applicable` and `fillratio` beside slice 6's `amount`):
> facing a water cauldron at level 1 the info readout reports exact
> `amount:333`, `capacity:1000` and `fillratio:0.333` (channel 5), at level
> 3 `full:15` and `fillratio:1`, and empty `empty:15` with `fillratio:0`.
> The pin's fluid handler answers capacity beside amount (resource-relative,
> so an empty tank's capacity reads 0 where upstream reads its declared
> maximum — recorded in the notes). Proven in game on the 0.2.12 bytes in
> the same run as every earlier leg (game built with the pin-built launcher
> while launcher 0.2.109 refuses the new SDK index); SELFTEST=G inverts the
> parsed level-1 ratio and fails naming the observed value. Version 0.2.11
> adds slice 11, the Machine Reader `fillratio` aspect
> (upstream `DOUBLE_ENERGYFILLRATIO`): the info readout reports the exact
> stored share of capacity (for example `fillratio:0.5` on a battery charged
> to 500,000 of 1,000,000 FE, `fillratio:1` full and `fillratio:0` empty, and
> `fillratio:1` on the Coal Generator at its full 32,000 FE) while the
> channel carries the ratio scaled to 0..15 (8 at half). The Machine
> Reader's energy family is now complete at this pin; `caninsert`,
> `canextract`, `isenergy`, `isreceiver` and `isprovider` stay refused by
> name because the pin handler exposes no such query. Proven in game on the
> 0.2.11 bytes in the same run as every earlier leg (game built with the
> pin-built launcher while launcher 0.2.109 refuses the new SDK index);
> SELFTEST=R inverts the parsed half-battery ratio and fails naming the
> observed value. Version 0.2.10 adds slice 10, the Machine Reader energy booleans `isfull`,
> `isempty` and `isnonempty` (upstream `BOOLEAN_ISENERGYFULL`,
> `BOOLEAN_ISENERGYEMPTY` and `BOOLEAN_ISENERGYNONEMPTY`): facing an empty
> Energy Battery the info readout reports exact `isempty:15` with `isfull:0`
> and `isnonempty:0`, and facing the full battery at 1,000,000 FE it reports
> exact `isfull:15` and `isnonempty:15` with `isempty:0` (the Coal Generator
> at its full 32,000 FE reads the same trio), while the channel and a writer
> probe carry the same 15/0. The booleans are pure functions of the per-side
> amount and capacity the slice 9 route already reads, so there is no new
> state; `caninsert`, `canextract`, `isenergy`, `isreceiver`, `isprovider`
> and `fillratio` stay refused by name because the pin handler exposes no
> can-receive, can-extract or simulate query. Proven in game on the 0.2.10
> bytes in the same run as every earlier leg (game built with the pin-built
> launcher while launcher 0.2.109 refuses the new SDK index); SELFTEST=B and
> SELFTEST=D invert the two parsed boolean channels and fail naming the
> observed values. Version 0.2.9 recuts the package at Horizon `7ec3f5b` (launcher 0.2.109) and
> adds slice 9, the Machine Reader `capacity` aspect (upstream
> `INTEGER_ENERGYCAPACITY`, refused by name since 0.2.7): facing a charged
> Energy Battery the info readout reports the exact declared capacity
> `capacity:1000000` unclamped while the channel and a writer's probe clamp
> to 15, and facing the Coal Generator it reports exact `capacity:32000`;
> reselecting `amount` reads the exact stored FE again on both faces
> (`amount:1000000`, `amount:32000`). The `fillratio` double aspect and the
> remaining machine aspects stand. Proven in game on the 0.2.9 bytes in the
> same run as every earlier leg (game built with the pin-built launcher
> while launcher 0.2.109 refuses the new SDK index); SELFTEST=K and
> SELFTEST=J invert the two parsed capacities and fail naming the observed
> values. Version 0.2.8 adds slice 8, the Coal Generator: a new machine block that
> burns coal at upstream's rate (20 FE per tick after a one-tick load, 1600
> ticks per coal) into a declared energy buffer of exactly one coal's
> generation (32000 FE), which a facing Machine Reader reads through the
> same energy route as the Energy Battery. The exact generated FE reads
> back in the info readout (energies east=amount:N, unclamped) while an
> adjacent cable network carries it clamped to 15: an unfuelled generator
> reads 0, mid-burn the stored FE is exactly 20 times the burning ticks,
> and one coal burned out reads exact 32000. Coal goes in by right-click
> or the operator fuel command (coal only, no GUI screen yet), and the
> generator pushes nothing to neighbours (upstream's push is not carried).
> Proven in game on the 0.2.8 bytes in the same run as every earlier leg;
> SELFTEST=C inverts the generated-FE expectation and fails. Version 0.2.7 adds slice 7, the Energy Battery and the Machine Reader: a new
> machine block storing FE in a declared energy buffer (upstream's 1,000,000 FE
> default capacity, charged through the pin's energy capability) and a new cable
> part that reads the stored amount on its face (upstream's amount aspect). The
> exact FE reads back in the info readout (energies east=amount:N, unclamped)
> while an adjacent cable network carries it clamped to 15, so a battery charged
> to 500000 FE reads exact 500000 with the channel at 15, an over-charge clamps
> to the 1000000 capacity, and an empty battery reads 0. The part item places by
> right-click like the other readers and its aspect is selected by the operator
> aspect command (amount only this slice; capacity, fillratio and every other
> machine aspect stand), and its recipe needs the uncarried variable transformer
> like the other part recipes. The Machine Reader is saved in the cable's block
> entity rather than a blockstate value (a seventh part value on six faces would
> exceed the block state limit), so it shows no part model on the cable yet.
> Proven in game on the 0.2.7 bytes in the same run as every earlier leg;
> SELFTEST=E inverts the charge expectation and fails. Version 0.2.6 adds slice 6, the Fluid Reader: a new cable part that reads
> the amount in tank 0 of the tank on its face (upstream's amount aspect).
> The exact millibuckets read back in the info readout (fluids east=amount:N,
> unclamped) while an adjacent cable network carries it clamped to 15, so a
> water cauldron at level 1 reads exact 333 and at level 3 exact 1000 with
> the channel at 15, and an empty tank reads 0. The part item places by
> right-click like the other readers, its aspect is selected by the operator
> aspect command (amount only this slice; totalamount, the other integer and
> boolean aspects and every typed aspect stand, and energy amounts stand
> until an energy store exists in this package), and its recipe needs the
> uncarried variable transformer like the other part recipes. The cable's
> status blockstate is dropped (six part values on six faces with status
> exceeded the block state limit); the writer keeps its inactive model and
> the status remains in the info readout. Proven in game on the 0.2.6 bytes
> in the same run as every earlier leg; SELFTEST=F inverts the amount
> expectation and fails. Version 0.2.5 adds slice 5, the Inventory Reader: a new cable part that
> counts the items in the container on its face (upstream's count aspect).
> The exact total reads back in the info readout (inventories east=count:N,
> unclamped) while an adjacent cable network carries it clamped to 15, so 7
> items read 7 at the cable and a writer's probe, 25 items read exact 25
> with the channel at 15, and an empty container reads 0. The part item
> places by right-click like the other readers, its aspect is selected by
> the operator aspect command (count only this slice; slots, the boolean
> aspects and every typed aspect stand), and its recipe needs the uncarried
> variable transformer like the other part recipes. Proven in game on the
> 0.2.5 bytes in the same run as every earlier leg; SELFTEST=I inverts the
> count expectation and fails. Version 0.2.4 adds slice 4, the `long` typed value: a Variable Store can now
> hold one exact signed 64-bit long (for example 3000000000) besides its
> integer or boolean, read back exact with digits intact while an adjacent
> cable network carries its level clamped to 15; a negative long reads exact
> with channel 0, and a value outside the 64-bit range is refused with the
> stored value unchanged. Every other value type still stands blocked
> (string and list under blocked(typed-value: value-types)). Proven in game
> on the 0.2.4 bytes in the same run as every earlier leg; SELFTEST=L inverts
> the long expectation and fails. Version 0.2.3 recuts the package to the
> campaign pin **`11cd443`** and adds
> **slice 3, the Variable Store minimum**: the `variablestore` block holding one
> exact typed integer or boolean value, the `variable` card item that creates
> an `integer:0` value in an empty store, `/integrateddynamics variable` to set
> the value (operator-only) and `/integrateddynamics info` on a store to read
> it back exact, and a touching store feeding its value's redstone level into
> the adjacent cable network (integer 42 stays exact in the store while the
> channel clamps to 15; boolean true/false read back exact). The logic
> programmer, materializer, proxy, delay, variable transformers and every
> other value type stay blocked(typed-value: part) — the 11cd443 SDK has no
> typed-value surface, so the subset is port-owned logic on the proven cable
> surfaces. Proven in game on the recut bytes: card click, integer 7 exact
> through the network to a writer (probe 7), 42 exact with clamp 15, both
> booleans, a negative integer, the two refusals, and every slice 1–2 leg
> (redstone network, World Reader six aspects) green in the same run;
> SELFTEST=T inverts the typed expectation and fails. Supersedes #852,
> closed because Horizon retired `.hnmod` (#17992). Version
> 0.2.2 (2026-11-21) moves the package to the campaign pin **`0a875da`** (the
> `fits` run against `0b14f8a` is the different-build proof) and adds **slice 2,
> the World Reader**: the `part_world_reader` item and part value, its aspect
> saved per cable face, the six World aspects that fit a redstone level (light,
> clear/rain/thunder, day/night), and `/integrateddynamics aspect`. The reader's
> rules are unit-tested (24 tests), the family is proven in game (glowstone 15 →
> stone 0, weather, day/night, item placement and two refusals), the control leg
> fails without the package, and `SELFTEST=1` fails at the new phase. The `fits`
> false positive on the type name `Parts` is gone (renamed `PartSlots`).
> 0.2.0 was the flat SDK package at `0b14f8a`; 0.2.1 fixed the registry review.

## Slice 29: the double typed value

**Chosen from** gap 1's remainder (the `blocked(typed-value: value-types)` row: after
`string` (slice 25) and `list` (slice 26), `double` is the next scalar upstream value
type on the same store/readout surface), gate-first (logged in
`ports/_shared/evidence/integrateddynamics-doublevalue/gate.log`). Upstream at tag
`1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, clone at
`ports/_shared/upstream/integrateddynamics`): `ValueTypeDouble.java:26` names the type
`double`, `:30-33` its default is `0D`, `:37-40` it serializes to a `DoubleTag` and
`:42-50` deserializes only `TAG_DOUBLE`, `:52-55` displays via `Double.toString`,
`:57-65` parses via `Double.parseDouble` with a refusal on `NumberFormatException`, and
`:108-116` increment/decrement step by one. The Redstone Writer has boolean and integer
value aspects only (`AspectWriteBuilders.java:263-265`), so a double has no redstone
conversion upstream. The `7ec3f5b` SDK has no typed-value or variable-store surface
(grep over `ports/_shared/sdk/7ec3f5b/crates` for
`variable_store|VariableStore|typed_value|TypedValue|materializer` finds only unrelated
`horizon-core/src/nbt.rs` and `horizon-mod-api/.../registration_value_tests.rs` hits) -
the slice is port-owned logic on the surfaces slices 3/4/25/26 proved:
`runtime::TypedValue`, `support::typed_at`/`set_typed_value`, the `variable` command and
the cable channel recompute. The pin's NBT stores a double as its IEEE bits
(`horizon-core/src/nbt.rs:68-80`, `Tag::Double(u64)`), which is the representation the
store payload keeps.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### What the slice does

- **`TypedValue::Double(u64)`** - a sixth variant beside `Integer`/`Boolean`/`Long`/
  `String`/`List`, holding the IEEE-754 bits. `parse("double", raw)` trims and parses the
  text as `f64` (refusing non-numeric text, as `Double.parseDouble` throws) and
  normalizes negative zero to zero; `type_name` is `double`; `exact_string` is
  `double:<Display>` (`double:1.5`, `double:2` for an integral 2.0, `double:NaN`);
  `redstone_level` is 0 (no double redstone conversion upstream).
- **Store** - `var_kind=double` with the payload in `var_double` as a `Tag::Double`
  (the pin's bits form); `/integrateddynamics variable <pos> double <text>` writes it
  and `/integrateddynamics info <pos>` reads it back exact. The type gate now lists
  `integer|boolean|long|double|string|list`; `nbt` is the refused-by-name example in
  phases S/AI/AJ/AM.
- **Through the cable network** - a touching store's double contributes redstone
  level 0 to the one strongest-reading channel, so an adjacent writer emits 0 and a
  probe reads 0 while the store keeps its exact double.
- **`TypedValue` operators** - `increment`/`decrement` step a double by one
  (`ValueTypeDouble.increment`/`decrement`), unit-tested; `not` refuses.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| `Double.toString` spells integral doubles `1.0`/`0.0` | Rust f64 Display spells them `1`/`0` (fractions and halves spell identically) | the readout is this port's harness line; the stored bits are identical |
| `Double.parseDouble` also accepts hex floats, `d`/`f` suffixes and `Infinity` | the decimal forms Rust's `f64` parser accepts (`NaN`, `inf` included); a Java-only spelling is refused | the same value model, the carried text subset |
| `-0.0` is a distinct value that prints `-0.0` | normalized to `0.0` at parse | the pin's NBT load normalizes negative zero, so the readout would otherwise change after a reload |
| `ValueDouble.equals` compares the primitive (`NaN != NaN`, `-0.0 == 0.0`) | the bits (`NaN == NaN`; after the normalization `-0.0` cannot be stored) | bit equality is the pin's `Tag::Double` equality; the only visible difference is that a NaN element equals itself |
| A list may hold double elements | a double in a comma text list still reads as string text (the list text form infers integer/boolean/string), though a saved double element decodes and prints | the list text form is slice 26's; a list of doubles is not required by this slice |

### Coverage (slice 29)

| family in the jar | state | where |
|---|---|---|
| double typed value exact (`double:1.5`, `double:-2.25`) | **tested** | unit (`a_typed_double_keeps_its_exact_value`); e2e AM `variable double:1.5` / `double:-2.25` |
| double channel contribution 0 | **tested** | e2e AM (integer differential channel 7 first, then channel 0 inactive, probe 0, lamp dark) |
| integral double spelling (`double:2`) and NaN | **tested** | unit (`a_typed_double_keeps_its_exact_value`) |
| negative zero normalization | **tested** | unit (`-0.0` equals `0.0`) |
| double increment/decrement operators, `not` refused | **tested** | unit (`a_double_steps_by_one_under_the_number_operators`) |
| malformed double and unported type refused, stored double unchanged | **tested** | e2e AM (`invalid double variable value`, `unknown variable type`, then `double:-2.25` re-read) |
| SELFTEST inversion names the observed value | **tested** | run 50270433565: `FAIL: AM (double exact): the stored variable is double:1.5, expected double:1.6 (selftest: must fail)` + `EXIT:1` |
| NBT, operators, item/fluid stacks | **blocked(typed-value: value-types)** | `nbt` refused by name in e2e S/AI/AJ/AM; unchanged |

### Red → green (slice 29, TDD)

1. **Red** hosted run **50263696964** (`ROUTE_DECISION backend=github kind=full
   runner_label=ubuntu-24.04`; branch `test/github-actions-integrateddynamics` @
   `64ae9cf`): `fmt.log` `EXIT:0`; `unit.log` -
   `error[E0599]: no variant, associated function, or constant named `Double` found for
   enum `runtime::TypedValue` in the current scope`, `EXIT:101`; the e2e job skipped by
   the `needs: ladder` gate.
2. **First green attempt** run **50264952427** (`ROUTE_DECISION backend=groundbox
   kind=full runner_label=groundbox-2vcpu-ubuntu-2404`): ladder green (85 tests, clippy
   0 warnings, package built twice byte-identical **219927 B** sha256 `b598aebe…`,
   check/fits `EXIT:0`); e2e red at phase S - the harness still used `double 1.5` as its
   "unported type" example, which now succeeds, so the expected refusal never came:
   `FAIL: an unported variable type was not refused: no reply` + `EXIT:1`. The example
   moved to `nbt {a:1}` (harness only, no product change).
3. **Green** hosted run **50266792530** (`ROUTE_DECISION backend=groundbox kind=full
   runner_label=groundbox-2vcpu-ubuntu-2404`; branch @ `850a707`): fmt `EXIT:0`,
   clippy `EXIT:0` (0 warnings), **85 tests passed**, native build `EXIT:0`; package
   built twice byte-identical **219927 B** sha256
   `b598aebee9108e1ede949c91844b7078cb0cca23fdd36fb82133c2dfd461735a`, check/fits
   `EXIT:0`; e2e default **PASS** + `EXIT:0` (AM: `double:1.5` exact, channel/probe 0,
   lamp dark, `double:-2.25` exact, malformed and `nbt` refused, stored double
   unchanged); the `SELFTEST=1` inverted leg
   `FAIL: H: the cable's value is 15, expected 14 (selftest, must fail)` + `EXIT:1`.
   `gh-slice.sh mirror` verified the artifact against `package-manifest.txt` and
   deployed it (`PACKAGE_SIZE=219927`, `PACKAGE_SHA256=b598aebe…`).
4. **SELFTEST=AG** run **50270433565** (`workflow_dispatch -f selftest_name=AG`,
   GitHub-hosted ubuntu-24.04): default leg **PASS** + `EXIT:0`; inverted leg
   `FAIL: AM (double exact): the stored variable is double:1.5, expected double:1.6
   (selftest: must fail)` + `EXIT:1`.

### In-game legs (slice 29)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`). No screenshots exported by this harness (headless parsed
legs only, no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default | `50266792530/e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AM (double exact, channel/probe 0, refusals leave it unchanged) |
| hosted SELFTEST=1 inverted | `50266792530/e2e-selftest.log` | **FAIL** `H: the cable's value is 15, expected 14 (selftest, must fail)` + `EXIT:1` |
| hosted SELFTEST=AG inverted | `50270433565/e2e-selftest.log` | **FAIL** `AM (double exact): the stored variable is double:1.5, expected double:1.6 (selftest: must fail)` + `EXIT:1` |
| hosted ladder | `50266792530/{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 85 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `50266792530/package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=b598aebe…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 219927 B sha256 `b598aebe…` |

Visual: headless (the harness launches the game with --headless and takes no screenshots), no frames, no visual claim

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

## Slice 30: the Entity Reader `health` aspect (gate: blocked)

**Chosen from** the brief's Goal (the `## Next slice` proposal recorded after slice 29),
gate-first (logged in
`ports/_shared/evidence/integrateddynamics-entityreader/gate.log`). The gate had two
halves, and they disagree:

- **The pin half passes.** The `7ec3f5b` SDK exposes entity reads to a block part:
  `LevelRef::entities_in(host, min, max)` (`host/levels.rs:399-403`,
  `generated/mod_api_generated_host.rs:1990`), `EntitiesHost::entity` /
  `entity_residency` (`host/entities.rs:14`, `:22`),
  `LivingHost::living_health` / `living_max_health` (`host/living.rs:102`, `:117`) and
  `EntityRef::living()` (`entity/types.rs:348`). No pin gap.
- **The upstream half fails.** The Entity Reader of Integrated Dynamics 1.38.2 has **no
  `health` aspect**. `PartTypeEntityReader.java:19-30` registers exactly five aspects:
  `itemframerotation` (integer), `entities` (list), `players` (list), `entity` (object)
  and `itemframecontents` (itemstack) - `Aspects.java:213-250`. `health` is a **double
  operator on an entity value** (`Operators.java:2196`,
  `operator.integrateddynamics.entity.health`), which needs the typed-value layer this
  port records as `blocked(typed-value: value-types)` since slice 3.

**Verdict: `blocked(no-upstream-health-aspect)`.** The briefed aspect does not exist
upstream, so there is nothing faithful to add: no version bump, no invented aspect, no
hosted run (the delivered 0.2.29 bytes are unchanged, 219,927 B sha256 `b598aebe…`).
The artefact wins over the brief's premise; the family's real aspects decide the next
slice (see `## Next slice`).

### Coverage (slice 30, the Entity Reader family)

| family in the jar | state | where |
|---|---|---|
| `part_entity_reader` item + part | **not ported** | the family's aspects decide it |
| aspect `itemframerotation` (integer 0..7) | **not ported; channel-fitting** | the only Entity Reader aspect the one-integer channel can carry; the next-slice proposal |
| aspects `entities` / `players` (lists), `entity` (object), `itemframecontents` (itemstack) | **blocked(typed-value: value-types)** | the port's standing typed-value block |
| `health` | **blocked(no-upstream-health-aspect)** | it is an operator over an entity object value (`Operators.java:2196`), not a reader aspect; it needs `blocked(typed-value: value-types)` first |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game leg ran: the briefed health aspect does not exist upstream, so the gate is the deliverable and no frame could show it), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked gate, no product bytes changed); single backend: no other backend tried

## Slice 31: the Entity Reader `itemframerotation` aspect

**Chosen from** the brief's Goal (the `## Next slice` proposal recorded after slice 30),
gate-first (logged in
`ports/_shared/evidence/integrateddynamics-entityreader/gate-itemframerotation.log`).
Upstream at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`,
clone `ports/_shared/upstream/integrateddynamics`): `PartTypeEntityReader.java:19-30`
registers five aspects; `Aspects.java:214-217` is `INTEGER_ITEMFRAMEROTATION`, which
reads `PROP_GET_ITEMFRAME` and then `itemFrame != null ? itemFrame.getRotation() : 0`;
`AspectReadBuilders.java:437-444` takes the target cell's AABB, keeps `ItemFrame`s and
selects the one whose yaw direction equals the target side's opposite - which
`PartTarget.fromCenter` (`PartTarget.java:24-28`) makes the part's own face. The pin's
`entities_in` does not walk hanging entities (its own doc: "frames, paintings and other
special entities are not on the entity-list walk"), so the port keys frames by
`entity_join_level` (dimension + floor of the join position), re-resolves each id on
every read and validates its cell and kind before reading `entity_nbt`.

### What the slice does

- **`Part::EntityReader`** - the part enum value, the item id
  `integrateddynamics:part_entity_reader`, and the saved-flag encoding: the cable's
  block entity carries `entity_<face>` (a byte) exactly like the Machine Reader's
  `machine_<face>`; the `part_<face>` state keeps its six values (46,656 states). The
  item places by right-click (AN2) or by the operator `part` command, and a face that
  holds a state part wins over a saved flag.
- **`EntityAspect::ItemFrameRotation`** - the one integer aspect (`itemframerotation`),
  saved per face under `aspect_<face>` and selected by `/integrateddynamics aspect`.
  The exact rotation is the `info` readout (`entities east=itemframerotation:3`) and the
  channel is the same value clamped to 0..15.
- **The frame read** - the item frame of the target cell whose saved `Facing` is the
  part's face, its `ItemRotation` modulo 8 (an absent tag reads 0); `minecraft:item_frame`
  and `minecraft:glow_item_frame` both count, fixed frames included (upstream never checks
  `isFixed` here).
- **The other four aspects** (`entities`, `players`, `entity`, `itemframecontents`) are
  refused by name: they are typed values, `blocked(typed-value: value-types)`.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| the frame is found with `level.getEntities(AABB, ItemFrame)` | through the join registry (`entity_join_level`), re-resolved and validated per read | the pin's `entities_in` does not walk hanging entities (its own documentation) |
| the frame is matched by its yaw (`Direction.fromYRot(yRotO)`) | matched by the saved `Facing` (the same direction as `Direction.get3DDataValue`) | the pin saves `Facing`, which is what the yaw encodes; the NBT is the read surface |
| the part is an ordinary multipart part | saved `entity_<face>` byte in the cable's block entity | a seventh `part_<face>` enum value is 117,649 states, over the pin's 65,536-state block limit |
| the aspect is a variable card in the part's slot | the operator `aspect` command saves `aspect_<face>` | the screen/card layer is out of scope (the port's standing shape) |

No upstream defect was found in this family.

### Coverage (slice 31, the Entity Reader family)

| family in the jar | state | where |
|---|---|---|
| `part_entity_reader` item + part | **tested** | e2e AN (placed by the operator command, read back in `info`) and AN2 (right-click placement on a cable face) |
| aspect `itemframerotation` exact | **tested** | e2e AN: empty cell 0, frame at 3 reads 3, frame at 0 reads 0 |
| `itemframerotation` channel and writer probe | **tested** | e2e AN: cable value 3 with probe 3 and the lamp lit, then 0 with the lamp dark |
| aspect selection and uncarried-aspect refusal | **tested** | e2e AN (`aspect itemframerotation` accepted, `aspect entities` refused by name) |
| `Facing` filter and `ItemRotation` modulo 8 | **tested** | unit `a_frame_compound_reads_its_rotation_only_for_the_facing_part` (facing match/mismatch, absent rotation 0, -1 reads 7) |
| aspect name round trip and channel level | **tested** | unit `the_item_frame_rotation_aspect_round_trips_its_name`, `an_item_frame_rotation_reads_exact_and_carries_its_level` |
| part status and face listing | **tested** | unit `an_entity_reader_keeps_its_cable_active_and_lists_its_face`, `an_entity_reader_is_a_known_part` |
| aspects `entities`, `players`, `entity`, `itemframecontents` | **blocked(typed-value: value-types)** | refused by name in AN; the standing typed-value block |
| SELFTEST inversion names the observed value | **tested** | run 50436863588: `FAIL: AN (rotation 3 channel): the cable's value is 3, expected 4 (selftest: must fail)` + `EXIT:1` |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Red → green (slice 31, TDD)

1. **Red** hosted run **50368293342** (GitHub-hosted ubuntu-24.04):
   `fmt.log` `EXIT:0`; `unit.log` - exactly the new test
   `runtime::tests::an_entity_reader_keeps_its_cable_active_and_lists_its_face` FAILED
   (`test result: FAILED. 89 passed; 1 failed`), the e2e job skipped by the
   `needs: ladder` gate.
2. **Clippy red** run **50369058193**: `cargo clippy -D warnings` failed on one unused
   import (`ENTITY_READER`), fixed in the next push. No product behaviour changed.
3. **Green** hosted run **50370091048** (GitHub-hosted ubuntu-24.04): fmt `EXIT:0`,
   clippy `EXIT:0` (0 warnings), **90 tests passed**, native build `EXIT:0`; package built
   twice byte-identical **225314 B** sha256
   `8050980024651db3e9df0130dd1b462b54dea659969281179cae358f9f0ea380`, check/fits
   `EXIT:0`; e2e default **PASS** + `EXIT:0` (AN: empty 0, rotation 3 exact with channel and
   probe 3, rotation 0 exact with the lamp dark, aspect select and refusal); the
   `SELFTEST=O` inverted leg
   `FAIL: AN (rotation 3 channel): the cable's value is 3, expected 4 (selftest: must fail)`
   + `EXIT:1`.
4. **Harness top-up** (this session): AN2 added - the part item is given and right-clicked
   onto a fresh cable face, asserting `north=entity_reader` in `info`. Harness-top-up hosted
   run **50432736559** (GitHub-hosted ubuntu-24.04, `ROUTE_DECISION backend=github kind=full
   runner_label=ubuntu-24.04`): ladder green (90 tests, clippy 0 warnings), package
   225314 B sha256 `80509800…` (the same bytes as run 50370091048 - the top-up is
   harness-only), check/fits `EXIT:0`; e2e default **PASS** + `EXIT:0` with AN2
   `Logic Cable at 210,102,8: parts … north=entity_reader …`; the `SELFTEST=O` inverted
   leg failed at AN as required (`EXIT:1`; its first attempt failed earlier at X on a
   click flake, "the right click did not put the coal in the generator: no reply", and the
   retry reached the inversion).
5. **Final packaging run 50436863588**: the port README had never reached the test branch
   (`gh-slice.sh prepare` copies a fixed subset without README.md), so the packed README
   was the author repo's old one and `verify-sdk-package` reported `package matches the
   tree: differs: README.md`. The port README was committed to the test branch
   (`da9fc39`) and the pipeline re-run (GitHub-hosted ubuntu-24.04): ladder green (90
   tests, clippy 0 warnings), package built twice byte-identical **225718 B** sha256
   `63584fbe706adcadf3b8504d3d45d7669bfd7dfd940bd7b924167702a6833d8c`, check/fits
   `EXIT:0`; e2e default **PASS** + `EXIT:0` (AN and AN2 as above); `SELFTEST=O`
   inverted leg `FAIL: AN (rotation 3 channel): the cable's value is 3, expected 4
   (selftest: must fail)` + `EXIT:1`.

### In-game legs (slice 31)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`). No screenshots exported by this harness (headless parsed
legs only, no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default | `50436863588/e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AN and AN2 |
| hosted SELFTEST=O inverted | `50436863588/e2e-selftest.log` | **FAIL** `AN (rotation 3 channel): the cable's value is 3, expected 4 (selftest: must fail)` + `EXIT:1` |
| hosted ladder | `50436863588/{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 90 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `50436863588/package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=63584fbe…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 225718 B sha256 `63584fbe…` |

Visual: headless (the harness launches the game with --headless and takes no screenshots), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Slice 32: the Block Reader `posx`/`posy`/`posz`/`light`/`block` aspects

**Chosen from** the brief's Goal (the `## Next slice` proposal recorded after slice 31),
gate-first (logged in
`ports/_shared/evidence/integrateddynamics-blockreader/gate.log`).
Upstream at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`,
clone `ports/_shared/upstream/integrateddynamics`): `PartTypeBlockReader.java:19-30`
registers nine aspects; `Aspects.java:157-208` carries the five whose value fits a
redstone channel - `BOOLEAN_BLOCK` (`block`, `getBlock() != Blocks.AIR`),
`INTEGER_POSX/POSY/POSZ` (`PartTarget.getTarget().getPos()`) and `INTEGER_LIGHT`
(`getMaxLocalRawBrightness`) - while `dimension`/`biome` (strings), `BLOCK` (the
block object) and `NBT` (the block entity's full NBT) need the variable system's
typed values.

### What the slice does

- **`Part::BlockReader`** - the part enum value, the item id
  `integrateddynamics:part_block_reader`, and the saved-flag encoding: the cable's
  block entity carries `blockreader_<face>` (a byte) exactly like the Machine
  Reader's `machine_<face>` and the Entity Reader's `entity_<face>`. The item places
  by right-click (AO) or by the operator `part` command (AP), and a face that holds
  a state part wins over a saved flag.
- **`BlockAspect`** - the five carried aspects, saved per face under `aspect_<face>`
  and selected by `/integrateddynamics aspect`; the default is `posx`.
- **The read** - `block_view` samples the target cell's position, its brightest
  local light (the World Reader's own `getMaxLocalRawBrightness` rule) and whether
  its block id is not `minecraft:air`; `block_reading` gives the exact integer (the
  boolean as 15/0) and the channel clamps it to 0..15.
- **`info`** reports `blocks east=posx:201,posy:102,posz:202,light:15,block:15`
  (every carried aspect of the face) beside the selected aspect in the aspects line.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| the part is an ordinary multipart part | saved `blockreader_<face>` byte in the cable's block entity | a ninth `part_<face>` enum value is far over the pin's 65,536-state block limit (the slice-6 census) |
| the aspect is a variable card in the part's slot | the operator `aspect` command saves `aspect_<face>` | the screen/card layer is out of scope (the port's standing shape) |
| the boolean value is a typed `ValueBoolean` | the exact readout is its channel `15/0` | the typed object form needs the variable system; every boolean readout in this port is its level (the inventory booleans' convention) |

No upstream defect was found in this family.

### Coverage (slice 32, the Block Reader family)

| family in the jar | state | where |
|---|---|---|
| `part_block_reader` item + part | **tested** | e2e AO (item right-click places `north=block_reader`) and AP (operator placement, `parts east=block_reader`) |
| aspects `posx`, `posy`, `posz` exact | **tested** | e2e AP: `blocks east=posx:201,posy:102,posz:202` |
| aspect `light` exact and channel | **tested** | e2e AP: glowstone `light:15` channel 15, stone `light:0` channel 0 |
| aspect `block` exact and channel | **tested** | e2e AP: stone `block:15` channel 15, air `block:0` channel 0 |
| channel clamp | **tested** | e2e AP: `posx` 201 clamps to 15 |
| aspect selection and uncarried-aspect refusal | **tested** | e2e AP (`aspect light`/`block` accepted, `aspect dimension` refused by name) |
| aspect name round trip | **tested** | unit `the_block_aspects_round_trip_their_names` |
| exact reading and clamp | **tested** | unit `a_block_reads_its_position_light_and_presence_exact_and_carries_the_clamp` |
| part status and face listing | **tested** | unit `a_block_reader_keeps_its_cable_active_and_lists_its_face`, `a_block_reader_is_a_known_part` |
| aspects `dimension`, `biome`, the block object, `tile` (NBT) | **blocked(typed-value: value-types)** | `dimension` refused by name in AP; the others are the standing typed-value block |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Red → green (slice 32, TDD)

1. **Red** hosted run **50444636359** (GitHub-hosted ubuntu-24.04, push twin):
   `fmt.log` `EXIT:0`; `unit.log` - exactly the new test
   `runtime::tests::a_block_reads_its_position_light_and_presence_exact_and_carries_the_clamp`
   FAILED (`not yet implemented`; `test result: FAILED. 93 passed; 1 failed`), the e2e job
   skipped by the `needs: ladder` gate. (An earlier push **50443651082** failed `fmt` on the
   new code before any test ran; the formatting was corrected and the red re-run above is
   the recorded one.)
2. **Green** hosted run **50446752548** (GitHub-hosted ubuntu-24.04, `workflow_dispatch`
   with `selftest_name=AP`, branch `test/github-actions-integrateddynamics` @ `d77e016`):
   fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), **94 tests passed**, native build `EXIT:0`;
   package built twice byte-identical **229849 B** sha256
   `b78ef4066b4026b59e9677f3f13e2d2a776aa4c373bf8f829b8f270626cf0454`, check/fits
   `EXIT:0`; e2e default **PASS** + `EXIT:0` (AO click; AP: glowstone
   `posx:201,posy:102,posz:202,light:15,block:15` channel 15, stone `light:0` with the
   coordinates unchanged channel 0, air `block:0`, aspect select and refusal); the
   `SELFTEST=AP` inverted leg
   `FAIL: AP (glowstone exact): posy is 102, expected 103 (selftest: must fail)` + `EXIT:1`.
3. An earlier green attempt **50445163371** had a green ladder and failed the default e2e
   on an unrelated click flake (`W2`: "the right click did not place the machine reader on
   the west face"); the same bytes were re-dispatched as 50446752548.

### In-game legs (slice 32)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`). No screenshots exported by this harness (headless parsed
legs only, no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default | `50446752548/e2e-human.log` | **PASS** + `EXIT:0`: every earlier phase plus AN, AN2, AO, O-P and AP |
| hosted SELFTEST=AP inverted | `50446752548/e2e-selftest.log` | **FAIL** `AP (glowstone exact): posy is 102, expected 103 (selftest: must fail)` + `EXIT:1` |
| hosted ladder | `50446752548/{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 94 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `50446752548/package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=b78ef406…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 229849 B sha256 `b78ef406…` |

Visual: headless (the harness launches the game with --headless and takes no screenshots), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Slice 33: the Block Reader's string aspects `dimension`/`biome` (the typed-value reader output)

**Chosen from** the `## Next slice` proposal recorded after slice 32, gate-first (logged in
`ports/_shared/evidence/integrateddynamics-blockstringaspects/gate.log`, verdict EXPRESSIBLE).
Upstream at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, clone
`ports/_shared/upstream/integrateddynamics`): `Aspects.java:162-165` is `STRING_DIMENSION`
(`read.string.block.dimension`, `world.dimension().location().toString()`) and `:200-207` is
`STRING_BIOME` (`read.string.block.biome`, the biome key at the target). The pin answers both:
`LevelRef::biome_at(host, pos) -> Option<String>` (`host/levels.rs:124`, the server's
`LevelReader.getBiome`) and `DimensionKey::id(host) -> Option<String>`
(`generated/mod_api_generated_host.rs:330`, the level's dimension id). The store side exists
since slice 25 (`TypedValue::String`, `var_string`), so this slice is the missing **reader
output** half: a string aspect's text becomes the network's carried typed value, written into
every Variable Store touching the network - the reader-to-variable bridge the remaining typed
aspects need. No new block, item or blockstate (the aspect name is already saved per face; the
cable stays 46,656 states).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### What the slice does

- **`BlockAspect::Dimension` and `BlockAspect::Biome`** - two new variants beside the five
  channel aspects (`ALL` is seven). `dimension` reads the level's dimension id, `biome` the
  biome key at the block on the reader's face; both are saved per face under `aspect_<face>`
  and selected by `/integrateddynamics aspect` (a placed part still defaults to `posx`).
- **`BlockTextView` + `block_text_reading`** - the pure rule: the exact text of a string
  aspect (`None` for a channel aspect), the empty string when the level has no biome at the
  target (upstream prints a bracketed marker only for an unregistered biome; the pin answers
  `None` for an unloaded position).
- **No redstone level** - `block_reading` returns 0 for both string aspects (upstream has no
  string-to-redstone conversion; the writer's value aspects are boolean and integer only), so
  the channel and every writer probe stay 0 while the store keeps the exact text.
- **The store bridge** - the network's first string-aspect reading (cable walk order, then
  face order) is written into every Variable Store touching the network when it differs from
  the stored value; the store keeps `string:<text>` exact and feeds its (0) redstone level
  back into the channel as before.
- **`blocks` info line** - now lists all seven aspects of a Block Reader face, the two strings
  as their text:
  `east=posx:…,posy:…,posz:…,light:…,block:…,dimension:minecraft:the_end,biome:minecraft:the_end`.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| A reader's string value is a variable on the network's variable system; a Variable Store holds variable items in its 45-slot inventory | the network carries one typed value (the first string reading in walk order) into every touching store's single saved value | the port's one-value store (slice 3) and one-integer channel (slice 1); the store is the variable holder and the bridge writes it |
| The aspect is picked in the part screen with a variable card | the operator `aspect` command saves `aspect_<face>` | the part screen is gap 3 (the port's standing shape) |
| An unregistered biome prints `[unregistered <biome>]` | an absent biome reads the empty string | the pin's `biome_at` answers `None` for an unloaded position and has no unregistered marker |
| Every reader's variable is independent on the network | multiple string readers on one network: the first in walk order is carried | per-part typed channels are gap 8; one carried value is this slice's minimum |

### Coverage (slice 33, the Block Reader family)

| family in the jar | state | where |
|---|---|---|
| aspect `dimension` exact as a typed value | **tested** | e2e AQ: store reads `string:minecraft:the_end` exact, cable `value 0; status inactive` |
| aspect `biome` exact as a typed value | **tested** | e2e AQ2: natural `string:minecraft:the_end`, then `/fillbiome` plains reads `string:minecraft:plains` and desert `string:minecraft:desert` (the differential) |
| string channel contribution 0 | **tested** | e2e AQ/AQ2 (`value 0; status inactive`; no writer output) |
| `info` aspects + blocks lines for the strings | **tested** | e2e AQ (`aspects east=dimension`, `blocks …dimension:minecraft:the_end,biome:minecraft:the_end`) |
| aspect selection + uncarried refusal | **tested** | e2e AP (`tile` refused by name after `block`), AQ/AQ2 (`dimension`/`biome` accepted) |
| text rule, absent biome, channel aspects | **tested** | unit `a_block_string_aspect_keeps_its_exact_text_and_carries_no_redstone_level` |
| aspect name round trip | **tested** | unit `the_block_aspects_round_trip_their_names` (seven) |
| SELFTEST inversion names the observed value | **tested** | run 50454216833: `FAIL: AQ (dimension exact): the stored variable is string:minecraft:the_end, expected string:minecraft:the_nether (selftest: must fail)` + `EXIT:1` |
| the block object and `tile` (NBT) | **blocked(typed-value: value-types)** | the store carries scalars and lists, not objects/NBT; `tile` refused by name in AP |

### Red → green (slice 33, TDD)

1. **Red** hosted run **50452543220** (push run, GitHub-hosted `ubuntu-24.04`; branch
   `test/github-actions-integrateddynamics` @ `2aad036`): `fmt.log` `EXIT:0`; `unit.log` -
   exactly the new test
   `runtime::tests::a_block_string_aspect_keeps_its_exact_text_and_carries_no_redstone_level`
   FAILED (`not yet implemented`; `test result: FAILED. 94 passed; 1 failed`),
   `EXIT:101`; the e2e job skipped by the `needs: ladder` gate. (A first push
   **50452056089** failed `fmt` on one over-long assertion line before any test ran; the
   line was split and the red re-run above is the recorded one.)
2. **Green** hosted run **50454216833** (`workflow_dispatch` with `selftest_name=AQ`,
   GitHub-hosted `ubuntu-24.04`, branch @ `bb26080`): fmt `EXIT:0`, clippy `EXIT:0`
   (0 warnings), **95 tests passed**, native build `EXIT:0`; package built twice
   byte-identical **231514 B** sha256
   `7f80ce0078c624a94f6cc98637634ea436c33ead50dc28d93d18657a06c835db`, check/fits
   `EXIT:0`; e2e default **PASS** + `EXIT:0` (AQ dimension exact, AQ2 plains/desert);
   the `SELFTEST=AQ` inverted leg failed as quoted above. `gh-slice.sh mirror` verified
   the artifact against `package-manifest.txt` and deployed it.

### In-game legs (slice 33)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`). No screenshots exported by this harness (headless parsed
legs only, no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default | `50454216833/e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AQ (`east=dimension`, store `string:minecraft:the_end`, channel 0) and AQ2 (biome the_end → plains → desert, channel 0) |
| hosted SELFTEST=AQ inverted | `50454216833/e2e-selftest.log` | **FAIL** `AQ (dimension exact): the stored variable is string:minecraft:the_end, expected string:minecraft:the_nether (selftest: must fail)` + `EXIT:1` |
| hosted ladder | `50454216833/{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 95 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `50454216833/package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=7f80ce00…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 231514 B sha256 `7f80ce00…` |

Visual: headless (the harness launches the game with --headless and takes no screenshots), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Slice 34: the World Reader's `time`/`totaltime` long aspects (the typed-value reader output)

**Chosen from** the `## Next slice` proposal recorded after slice 33, gate-first (logged in
`ports/_shared/evidence/integrateddynamics-worldtime/gate.log`, verdict EXPRESSIBLE).
Upstream at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, clone
`ports/_shared/upstream/integrateddynamics`): `Aspects.java:801-804` is `LONG_TIME`
(`read.long.world.time`, `Level.getDayTime`), `:805-808` is `LONG_TOTALTIME`
(`read.long.world.totaltime`, `Level.getGameTime`), both `PROP_GET_LONG` over
`PROP_GET_WORLD`. The pin answers both: `LevelRef::day_time(host) -> Option<i64>` and
`game_time(host) -> Option<i64>` (`mod_api_generated_host.rs:2079,:2085`, the server's
`Level.getDayTime`/`getGameTime`). The store side exists since slice 4
(`TypedValue::Long`, `var_long`) and the reader-to-variable bridge since slice 33, so this
slice is the missing **reader output** half for longs: a World Reader long aspect's exact
value is written into every Variable Store touching the network. No new block, item or
blockstate (the aspect name is already saved per face; the cable stays 46,656 states).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### What the slice does

- **`WorldAspect::Time` and `WorldAspect::TotalTime`** - two new variants beside the six
  channel aspects (`ALL` is eight). `time` and `totaltime` are saved per face under
  `aspect_<face>` and selected by `/integrateddynamics aspect` (a placed part still
  defaults to `light`).
- **`WorldLongView` + `world_long_reading`** - the pure rule: the exact day time for
  `time`, the exact game time for `totaltime`, `None` for a channel aspect.
- **No redstone level** - `world_reading` returns 0 for both (upstream's writer value
  aspects are boolean and integer only), so the reader's own channel contribution is 0.
- **The store bridge** - the network's first typed reading (string or long; cable walk
  order, then face order) is written into every Variable Store touching the network when
  it differs from the stored value; the store keeps `long:<n>` exact and feeds its clamped
  redstone level back into the channel as before.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| A reader's long value is a variable on the network's variable system; a Variable Store holds variable items in its 45-slot inventory | the network carries one typed value (the first long reading in walk order) into every touching store's single saved value | the port's one-value store (slice 3) and one-integer channel (slice 1) |
| The aspect is picked in the part screen with a variable card | the operator `aspect` command saves `aspect_<face>` | the part screen is gap 3 (the port's standing shape) |
| A long aspect's value can feed a writer through an operator | no long-to-redstone conversion: the reader contributes 0; the store's own long still feeds the channel clamped 0..15 | upstream's redstone write builders cover boolean and integer only |
| Every reader's variable is independent on the network | multiple long readers on one network: the first in walk order is carried | per-part typed channels are gap 8; one carried value is this slice's minimum |

### Coverage (slice 34, the World Reader family)

| family in the jar | state | where |
|---|---|---|
| aspect `time` exact as a typed value | **tested** | e2e AR: store reads `long:6000` exact at noon (clock paused), reader channel contribution 0 before the store, the store's clamp 15 after |
| aspect `time` at midnight | **tested** | e2e AR: `long:18000` exact |
| aspect `totaltime` exact as a typed value | **tested** | e2e AR2: store reads the exact game time; the day time set to half of it reads back exact through `time`; `totaltime` stays at least it |
| aspect selection | **tested** | e2e AR/AR2 (`aspect time`/`totaltime` accepted and reported by the parsed command reply) |
| long rule, channel contribution, `None` for channel aspects | **tested** | unit `a_world_long_aspect_keeps_its_exact_value_and_carries_no_redstone_level` |
| aspect name round trip (eight) | **tested** | unit `the_eight_world_aspects_round_trip_their_names` |
| SELFTEST inversion names the observed value | **tested** | run 50477025917: `FAIL: AR (time exact): the stored variable is long:6000, expected long:6001 (selftest: must fail)` + `EXIT:1` |
| the remaining six World aspects (`raincountdown`, `ticktime`, `daytime`, `tps`, `name`, `players`) | **blocked(typed-value: value-types)** | integer/double/string aspects the store cannot all carry; not attempted this slice |

### Red → green (slice 34, TDD)

1. **Red** hosted run **50460664657** (push run, GitHub-hosted `ubuntu-24.04`; branch
   `test/github-actions-integrateddynamics` @ `0a45847`): `fmt.log` `EXIT:0`; `unit.log` -
   exactly the new test
   `runtime::tests::a_world_long_aspect_keeps_its_exact_value_and_carries_no_redstone_level`
   FAILED (`not yet implemented`; `test result: FAILED. 95 passed; 1 failed`), `EXIT:101`;
   the e2e job skipped by the `needs: ladder` gate.
2. **Green** hosted run **50477025917** (`workflow_dispatch` with `selftest_name=AR`,
   GitHub-hosted `ubuntu-24.04`; branch @ `1bb8d48`; the same bytes passed the ladder and
   default e2e on Groundbox run 50468098169 before the AR inverted leg was dispatched):
   fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), **96 tests passed**, native build `EXIT:0`;
   package built twice byte-identical **231943 B** sha256
   `86d191819ce38b57b7847886f42dcc7cf9fa801c963a1c9feb9a9bbef8ae89f3`, check/fits `EXIT:0`;
   e2e default **PASS** + `EXIT:0`; the `SELFTEST=AR` inverted leg failed as quoted above.
3. **Package rebuild (the final bytes).** `verify-sdk-package.py` then reported
   `package matches the tree: differs: README.md`: the package embeds README.md and the
   test branch still carried the old slices-1-8 copy (prepare copies no README). The
   current README was committed to the branch and the pipeline re-ran (run **50482287161**,
   GitHub-hosted `ubuntu-24.04`, `selftest_name=AR`): fmt/clippy `EXIT:0`, 96 tests passed,
   package twice byte-identical **232403 B** sha256
   `ce19464edfe6840a377010c0c6413fd61c7e370fca636378d026ba16d783b2ca`, check/fits
   `EXIT:0`; e2e default **PASS** + `EXIT:0`; `SELFTEST=AR` inverted **FAIL** + `EXIT:1`;
   `verify-sdk-package.py integrateddynamics` 1/1 verified.

### In-game legs (slice 34)

Hosted: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`). No screenshots exported by this harness (headless parsed
legs only, no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default (Groundbox 50468098169; same bytes) | `github-actions-probes/integrateddynamics/run-50468098169/e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AR (`long:6000` at noon, `long:18000` at midnight, channel 0 before the store and 15 after) and AR2 (totaltime 12957 exact, time 6478 = half, totaltime 13035 >= it) |
| hosted default + SELFTEST=AR inverted (GitHub 50477025917) | `.../run-50477025917/e2e-human.log`, `e2e-selftest.log` | default **PASS** + `EXIT:0`; inverted **FAIL** `AR (time exact): the stored variable is long:6000, expected long:6001 (selftest: must fail)` + `EXIT:1` |
| hosted ladder (50477025917) | `.../{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 96 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `.../run-50482287161/package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=ce19464e...`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 232403 B sha256 `ce19464e...` (the rebuild after README was committed to the branch; the earlier bytes were 231943 B `86d19181...`) |

Visual: headless (the harness launches the game with --headless and takes no screenshots), no frames, no visual claim

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full run=50468098169 runner_label=groundbox-2vcpu-ubuntu-2404; default e2e PASS); first tried groundbox again for the SELFTEST=AR leg -> failed: held on exhausted wallet (free minutes used, run 50470470090 queued ~1 h then cancelled); fallback github run 50477025917 (SELFTEST=AR inverted leg FAIL as required, EXIT:1)

## Slice 35: the World Reader's `daytime` integer aspect (the integer bridge arm)

**Chosen from** the `## Next slice` proposal recorded after slice 34, gate-first (logged in
`ports/_shared/evidence/integrateddynamics-daytime/gate.log`, verdict EXPRESSIBLE).
Upstream at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, clone
`ports/_shared/upstream/integrateddynamics`): `Aspects.java:788-790` is `INTEGER_DAYTIME`
(`read.integer.world.daytime`, `(int) (world.getDayTime() % MinecraftHelpers.MINECRAFT_DAY)`), a
`PROP_GET_INTEGER` over `PROP_GET_WORLD`; its own game test (`GameTestsAspectsReadWorld.java:102-103`)
sets the day time to `1000 + 10 * MINECRAFT_DAY` and asserts `ValueInteger.of(1000)` - the modulo,
not the raw clock. The pin answers the clock: `LevelRef::day_time(host) -> Option<i64>`
(`mod_api_generated_host.rs:2085`, the server's `Level.getDayTime`). The store side exists since
slice 3 (`TypedValue::Integer`, `var_int`) and the reader-to-variable bridge since slices 33-34, so
this slice is the **integer bridge arm** beside the long and string ones: the first integer typed
reading on the network is written into every touching Variable Store, and its clamp is the
reader's channel contribution (upstream's integer writer clamps; the long arm has no level).
No new block, item or blockstate (the aspect name is saved per face; the cable stays 46,656
states).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### What the slice does

- **`WorldAspect::DayTime`** - a ninth variant beside the eight (`ALL` is nine), saved per face
  under `aspect_<face>` and selected by `/integrateddynamics aspect` (a placed part still
  defaults to `light`).
- **`MINECRAFT_DAY` (24,000) and `world_daytime(day_time)`** - upstream's
  `(int) (getDayTime() % MINECRAFT_DAY)`: Java's remainder, so the sign follows the dividend.
- **`world_integer_reading(aspect, view)`** - the exact integer for `daytime`, `None` otherwise.
- **The channel** - `world_reading(DayTime, view)` is the integer's clamp 0..15 (1000 reads 15),
  so the reader contributes it directly, unlike the long arm's 0.
- **The store bridge** - the integer is written into every touching store; a store that held a
  long is replaced (`var_kind` long -> integer) and keeps `integer:1000` exact.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| A reader's integer value is a variable on the network's variable system | the network carries one typed value (the first integer reading in walk order) into every touching store's single saved value | the port's one-value store (slice 3) and one-integer channel (slice 1) |
| The aspect is picked in the part screen with a variable card | the operator `aspect` command saves `aspect_<face>` | the part screen is gap 3 (the port's standing shape) |
| Every reader's variable is independent on the network | multiple typed readers on one network: the first in walk order is carried | per-part typed channels are gap 8; one carried value is this slice's minimum |

### Coverage (slice 35, the World Reader family)

| family in the jar | state | where |
|---|---|---|
| aspect `daytime` exact as a typed value | **tested** | e2e AS: the day time set absolute 1000 (clock paused) reads `integer:1000` exact in the store, then `/time set 18000` reads `integer:18000` exact |
| aspect `daytime` channel clamp | **tested** | e2e AS: the cable channel is 15 at both 1000 and 18000 (the clamp of the integer) |
| the integer bridge arm replaces a carried long | **tested** | e2e AS: the store held a long from AR/AR2 and reads `integer:` after the aspect switch |
| modulo rule, sign, clamp, `None` for other aspects | **tested** | unit `an_integer_world_aspect_reads_the_day_time_modulo_the_day` |
| aspect name round trip (nine) | **tested** | unit `the_nine_world_aspects_round_trip_their_names` |
| SELFTEST inversion names the observed value | **tested** | run 50494093313: `FAIL: AS (daytime exact): the stored variable is integer:1000, expected integer:1001 (selftest: must fail)` + `EXIT:1` |
| the remaining five World aspects (`raincountdown`, `ticktime`, `tps`, `name`, `players`) | **blocked(<symbol>)** | a grep of the pin's host surface finds no rain-time, server tick-time or level-name handle (`level_day_time`/`level_game_time` are the only clock reads); not attempted this slice |

### Red → green (slice 35, TDD)

1. **Red** hosted run **50489571088** (push run, GitHub-hosted `ubuntu-24.04`; branch
   `test/github-actions-integrateddynamics` @ `cfaa4da`): `fmt.log` `EXIT:0`; `unit.log` had 19
   compile errors, every one in the new test's names (`E0599` no variant `DayTime`, `E0425` no
   function `world_integer_reading` / no value `MINECRAFT_DAY`, `E0560` `WorldView` has no field
   `day_time`), `EXIT:101`; the e2e job skipped by the `needs: ladder` gate. (A first green attempt
   **50493374295** failed `fmt --check` on the new let-chain's line layout; the chain was re-flowed
   like the long arm above it, and the run below is the recorded one.)
2. **Green** hosted run **50494093313** (`workflow_dispatch` with `selftest_name=AS`,
   GitHub-hosted `ubuntu-24.04`; branch @ `e5e4510`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings),
   **97 tests passed**, native build `EXIT:0`; package built twice byte-identical **233192 B**
   sha256 `36590eb1737e31bc5f3bc423c44e97f36a974f3e6017e106fe6e3570255a3dfc`, check/fits
   `EXIT:0`; e2e default **PASS** + `EXIT:0`; the `SELFTEST=AS` inverted leg failed as quoted
   above. `gh-slice.sh mirror` verified the artifact against `package-manifest.txt` and deployed
   it.

### In-game legs (slice 35)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`), final run dispatched manually as
`gh workflow run test-pipeline.yml --ref test/github-actions-integrateddynamics -f selftest_name=AS`
and watched/mirrored by `gh-slice.sh` (its dispatch has no selftest-name passthrough). No
screenshots exported by this harness (headless parsed legs only, no visual claim).

| Leg | Log | Result |
|---|---|---|
| hosted default | `50494093313/e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AS (the store reads `integer:1000` at day time 1000, then `integer:18000` after `/time set 18000`, the cable channel 15 both times) |
| hosted SELFTEST=AS inverted | `50494093313/e2e-selftest.log` | **FAIL** `AS (daytime exact): the stored variable is integer:1000, expected integer:1001 (selftest: must fail)` + `EXIT:1` |
| hosted ladder | `50494093313/{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 97 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `50494093313/package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=36590eb1...`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 233192 B sha256 `36590eb1...` |

Visual: headless (the harness launches the game with --headless and takes no screenshots), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Slice 36: the Inventory Reader aspect set proven in game (the recorded AT inversion, no product change)

**Chosen from** the `## Next slice` proposal recorded after slice 35 (the Inventory Reader's
remaining channel aspects), gate-first in this session (logged in
`ports/_shared/evidence/integrateddynamics-inventoryaspects-at/gate.log`):
`licence-gate.py integrateddynamics` exit 0 (`MIT status=ported -> dispatchable`),
`dispatch-gate.py integrateddynamics` exit 0 (`registry -> OURS on main (status=ported):
publish an Update, never an Add`), registry `main` newest record **0.2.34** (published
2026-12-19) with **no open** `submit/integrateddynamics-*` PR, delivered package 0.2.34
233,192 B sha256 `36590eb17…5a3dfc`.

**The family was already ported (slice 13), so this slice adds no product bytes.**
`InventoryAspect::ALL` is the eight aspects (`count`, `slots`, `slotsfilled`, `full`, `empty`,
`nonempty`, `applicable`, `fillratio`; `src/runtime.rs:414-424`), `inventory_reading` carries
every arm (`:473-484`), and the harness already asserts them separately in phase U (empty,
7, 25 and 27 items) and together in U3/U4. What was missing was the **recorded
counterfactual**: `SELFTEST=AT` flips U3's expected `slotsfilled` to 3, and no run had ever
been recorded with it. This slice is that AT re-verification on the delivered bytes: no
version bump, 0.2.34 unchanged.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Hosted run (Tier G)

- Branch `test/github-actions-integrateddynamics` @ `ba6aada` (`gh-slice.sh prepare`,
  2026-12-19T14:55:08Z) carries **exactly this tree's product bytes**: `src/runtime.rs`,
  `src/support.rs`, `src/lib.rs`, `horizon-mod.toml`, `Cargo.toml` and `README.md` are sha256-
  identical, `assets/`/`data/` diff empty, and `tools/e2e.sh` differs only in the hosted
  `CLONE`/`PORT` adaptation.
- Run **50501679625** (`workflow_dispatch`, `-f selftest_name=AT`, GitHub-hosted
  `ubuntu-24.04`, title `test-pipeline AT ubuntu-24.04`): ladder job success
  14:59:23-15:01:30Z, e2e job success 15:07:53-15:25:34Z.
- Ladder: fmt `EXIT:0`; **97 tests passed** (`unit.log`); clippy `EXIT:0`, **0 warnings**;
  native build `EXIT:0`.
- Package duty (hosted): built twice **byte-identical** 233,192 B sha256
  `36590eb1737e31bc5f3bc423c44e97f36a974f3e6017e106fe6e3570255a3dfc`
  (`BUILD1_SHA256=BUILD2_SHA256`, `BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`;
  `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it - the same
  bytes already delivered and on `main`.
- Default e2e: **PASS** + `EXIT:0`; U3 on the 2-stack chest reads `slots:27` (channel 15,
  the clamp), `slotsfilled:2` (channel 2), `empty:0`, `nonempty:15`, `full:0`,
  `applicable:15`; U4 on the absent container reads `slots:0` and `applicable:0`; U on the
  empty chest reads `empty:15` and `nonempty:0`.
- Inverted `SELFTEST=AT`: **FAIL** `U3 (2 stacks slotsfilled exact): the exact slotsfilled
  inventory reading is 2, expected 3 (selftest: must fail)` + `EXIT:1`.

### Coverage (slice 36, the Inventory Reader family)

| family in the jar | state | where |
|---|---|---|
| aspect `slots` exact (27) + channel clamp | **tested** | U/U3: `inventories east=slots:27`, cable value 15 |
| aspect `slotsfilled` exact 0/1/2/27 | **tested** | U/U3: empty 0, 7 items 1, 25 items 2, all filled 27, 2-stack chest 2 |
| booleans `full`/`empty`/`nonempty`/`applicable` exact 15/0 | **tested** | U/U3/U4: empty chest `empty:15`, `nonempty:0`, `full:0`, `applicable:15`; full chest `full:15`; absent container `applicable:0` |
| aspect `fillratio` exact quotient | **tested** | U: `fillratio:0.037037037037037035` at 1/27 filled |
| the AT counterfactual names the observed value | **tested** | run 50501679625 `e2e-selftest.log`: `… is 2, expected 3 (selftest: must fail)` + `EXIT:1` |
| aspect `count` (slice 5) | **tested same run** | U: 0/7/25/27 exact, channel clamp 15 |
| aspects `itemstacks` (list) / item-stack slot | **blocked(typed-value: value-types)** | refused by name in U |
| the Inventory Reader part recipe | **not carried** | needs `variable_transformer_input` (gap 1) |

### Red → green (slice 36, TDD)

No red run for new code: this slice changes no product bytes. The family's red is slice 13's
recorded one (`sdk-test-red-forwarded.log` in
`ports/_shared/evidence/integrateddynamics-inventoryaspects/`: the new inventory tests
failed forwarded, exit 101, before the eight `InventoryAspect` arms existed). This slice's
new evidence is the **counterfactual**: the AT inverted leg above, whose failure names the
observed 2 - the assertion really reads the in-game value.

Visual: headless (the harness runs the game with --headless and the run exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Slice 37: the Energy Battery auto-export ticker

**Chosen from** slice 7's coverage row ("battery auto-export ticker, network fill,
variable-capacity stacks, creative battery, charge-preserving drop | not ported")
and its deviation row ("the battery drains to neighbours under a redstone signal
(`Ticker`) … the auto-export ticker is a later machines slice"), gate-first in this
session (logged in `ports/_shared/evidence/integrateddynamics-batteryexport/gate.log`):
`licence-gate.py` exit 0 (MIT, ported -> dispatchable), `dispatch-gate.py` exit 0
(ours on main: publish an Update), `precheck-mod.py` exit 3 (already ported - a
continuation, not a new dispatch), registry `main` newest record 0.2.34 with no open
`submit/integrateddynamics-*` PR, delivered package 0.2.34 233,192 B sha256
`36590eb1…5a3dfc`.

Upstream at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`,
clone `ports/_shared/upstream/integrateddynamics`):
`BlockEntityEnergyBattery.Ticker.update` (`BlockEntityEnergyBattery.java:171-187`)
runs on every battery tick and, when `getEnergyStored() > 0 && level.hasNeighborSignal(pos)`,
calls `addEnergy(min(getEnergyPerTick(), getEnergyStored()))` (:176-178).
`addEnergy` (:156-160) fills the neighbours (`EnergyHelpers.fillNeigbours`, the total
accepted) and then `extractEnergy(filled, false)` (:145-155) caps the removal at
`getEnergyPerTick()` and takes exactly that total out of its own storage.
`EnergyHelpers.fillNeigbours` (`EnergyHelpers.java:80-90`) walks the six
`Direction.values()` in order, asks each neighbour's `IEnergyStorage` on the side
facing back, and stops when the energy runs out.

### What the slice does

- **`battery_export_amount(stored, capacity, powered)`** (runtime): the tick rule -
  `min(stored, battery_energy_per_tick(capacity))` when powered and positive, 0 otherwise.
- **Battery tick** (`BatteryEntity`): the block entity now requests ticks and queues
  itself at its own tick, like the generator's and basin's.
- **Auto-export** at `level_tick_post`, before the cables recompute: a queued battery
  that a neighbour signal powers pushes one tick's rate into its six neighbours'
  `ENERGY` handlers in face order (each insert its own transaction) and writes its own
  charge down by exactly what they accepted; a battery with no signal or no charge does
  nothing. A facing Machine Reader's channel sees the post-export charge in the same tick.
- No new block, item or blockstate: the battery and its declared buffer are slice 7's.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The Ticker drains to neighbours through `fillNeigbours` then `extractEnergy` | the same rule at the port's `level_tick_post` cadence, the neighbours through the pin's `ENERGY` handler, the source through the block entity's saved int | the pin's block entity is out of the world during its own tick; this is the proven post-tick write route (generator, basin) |
| `hasNeighborSignal(pos)` | `LevelRef::has_neighbor_signal` | the pin's same vanilla read |
| The battery's capacity is persisted per stack and a creative battery reads `Integer.MAX_VALUE` | one declared 1,000,000 FE buffer | unchanged from slice 7; variable capacity and the creative battery stay not ported |
| A broken battery drops with its charge (`copy_energy_battery_data`) | self-drop loot only | unchanged; the `block_drops` + `minecraft:block_entity_data` route is a later slice |
| The battery also fills from its network's energy element | not carried | the network element has no pin surface; the redstone drain is this slice's half |

### Coverage (slice 37)

| family in the jar | state | where |
|---|---|---|
| one-tick auto-export under a redstone signal | **tested** | AU: source 500000 → 498000 exactly, receiver with exactly 2000 FE of room 998000 → 1000000 |
| no-signal control and stop-on-signal-removal | **tested** | AU: the source holds 500000 across 30 unpowered ticks; after the block is removed both sides hold |
| full drain and conservation into a fresh receiver | **tested** | AU: source 0, fresh receiver 498000 |
| the SELFTEST counterfactual names the observed 2000 | **tested** | run 50543353732 `e2e-selftest.log`: `FAIL: AU (one-tick export): the battery exported 2000 FE, expected 1999 (selftest: must fail)` + `EXIT:1` |
| network fill, variable-capacity stacks, creative battery, charge-preserving drop | **not ported** | see deviations; unchanged from slice 7 |

### Red → green (slice 37, TDD)

1. **Red** hosted run **50541614572** (branch `test/github-actions-integrateddynamics` @
   `b434bce`, GitHub-hosted `ubuntu-24.04`): fmt `EXIT:0`; `unit.log` carried exactly the
   new test's compile errors - `error[E0425]: cannot find function battery_export_amount in
   this scope` ×5 - `EXIT:101`; the e2e job skipped by the `needs: ladder` gate. (An earlier
   attempt **50540681451** @ `d6a3a05` was fmt-red on the new test's line layout and is
   superseded.)
2. **Green** hosted run **50543353732** (`workflow_dispatch` `-f selftest_name=AU`,
   `test-pipeline AU ubuntu-24.04`, branch @ `38a4b76`, at pin
   `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): fmt `EXIT:0`; **98 tests passed**;
   clippy `EXIT:0`, 0 warnings; native build `EXIT:0`; package built twice byte-identical
   **234521 B** sha256 `32517eae944db7ca953a32412f9c68cfd15b75533250f616b073fa8693f4bb07`
   (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e **PASS** + `EXIT:0`;
   the `SELFTEST=AU` inverted leg failed as quoted above.

### In-game legs (slice 37)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`), dispatched manually (`gh workflow run test-pipeline.yml
--ref … -f selftest_name=AU`) and watched/mirrored by `gh-slice.sh`
(`watch-bg`/`await`/`mirror`). The harness now launches `--offscreen` (not `--headless`)
and captures one frame in the default leg (`SHOT_DIR`), as the owner ruling requires;
the shot gate recorded `SHOT_GATE=PASS run=50543353732 mod=integrateddynamics frames=1`.

| Leg | Log | Result |
|---|---|---|
| hosted default | `50543353732/e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AU (500000/998000/500000 charged; 500000 held unpowered; after the redstone block 498000/1000000; both held after removal; control 500000; drain to 0/498000) |
| hosted SELFTEST=AU inverted | `50543353732/e2e-selftest.log` | **FAIL** `AU (one-tick export): the battery exported 2000 FE, expected 1999 (selftest: must fail)` + `EXIT:1` |
| hosted ladder | `50543353732/{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 98 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `50543353732/package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=32517eae…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 234521 B sha256 `32517eae…` |
| screenshot | `integrateddynamics/shots-50543353732/energy-battery-export.png` sha256 `a33970b5…` | read-open: the battery pair and the redstone block beside the source, chat readout 498000/1000000/500000 matching the parsed assertions; verdict in `evidence/integrateddynamics/slice37-shots-verdict.txt`; PNG deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 a33970b5fd131124852126965964fbae2a8110ef991f63407e98f3ea9a40b81c, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Slice 38: the charge-preserving Energy Battery drop

**Chosen from** slice 7's coverage row ("battery auto-export ticker, network fill,
variable-capacity stacks, creative battery, charge-preserving drop | not ported") and
its deviation row ("A broken battery drops with its charge (`copy_energy_battery_data`
loot function) | self-drop loot only"), gate-first in this session (logged in
`ports/_shared/evidence/integrateddynamics-batteryexport/gate.log` and refreshed here):
`licence-gate.py` exit 0 (MIT, ported -> dispatchable), `dispatch-gate.py` exit 0 (ours
on main: publish an Update, never an Add), registry `main` newest record **0.2.35**
(published 2026-12-19) with no open `submit/integrateddynamics-*` PR, delivered package
0.2.35 234,521 B sha256 `32517eae…3f4bb07`.

Upstream at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`):
the Energy Battery's loot table carries `copy_energy_battery_data`, a loot function
that moves the block entity's stored `energy` onto the dropped item, so a broken
battery's item holds its charge and placing it puts the charge back (the capacity is
the stack's persisted value upstream; see deviations).

### What the slice does

- **`battery_carried_energy(stored, capacity)` / `battery_restored_energy(saved, capacity)`**
  (runtime): the drop carries the stored charge clamped to the declared buffer, or
  nothing when empty; a placed payload clamps back to the buffer.
- **`block_drops` on the mod** (`support::on_block_drops`): a broken Energy Battery's
  drop stack gets vanilla's `minecraft:block_entity_data` component, tagged with the
  battery block entity's type id, carrying the battery's saved `energy`.
- **`BatteryItemPart`** (`on_block_placed_by`, `support::on_battery_placed_by`): vanilla
  merges the item's block entity data on placement; the part clamps the merged charge to
  the declared 1,000,000 FE buffer and writes it back when it differs.
- No new block, item or blockstate: the battery and its declared buffer are slice 7's.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| A Java loot function (`copy_energy_battery_data`) copies the block entity onto the item | `block_drops` writes the saved `energy` as vanilla's `minecraft:block_entity_data`; `on_block_placed_by` clamps it | the pin exposes no loot-function surface for a mod's own function; this is the campaign-proven block-entity-data route (`rftoolsutility` tank) |
| The capacity is persisted per stack and a creative battery holds `Integer.MAX_VALUE` | one declared 1,000,000 FE buffer; any payload clamps to it on placement | variable-capacity stacks have no pin surface (unchanged from slice 7) |
| The item's data is applied by `BlockItem.updateCustomBlockEntityTag` | vanilla applies it; the item Part only clamps | the same vanilla placement step, proven by the tank |

### Coverage (slice 38)

| family in the jar | state | where |
|---|---|---|
| a charged battery's drop keeps its charge and restores it | **tested** | AV: charged 500000, survival break with an iron pickaxe, picked up, placed - `info` parses `energy 500000` |
| an empty battery's drop carries nothing | **tested** | AV: empty battery broken and placed by the same cycle parses `energy 0` (the control) |
| a fresh item places an empty battery | **tested** | AV: a command-given item placed by the same cycle parses `energy 0` |
| an over-capacity payload clamps on placement | **tested** | AV: a doctored 2,000,000 payload reads `energy 1000000` after placement |
| the SELFTEST counterfactual names the observed 500000 | **tested** | run 50567039948 `e2e-selftest.log`: `FAIL: AV (restored charge): the battery holds 500000, expected 499999 (selftest: must fail)` + `EXIT:1` |
| variable-capacity stacks, creative battery, network fill | **not ported** | unchanged from slice 7 (see deviations) |

### Red → green (slice 38, TDD)

1. **Red** hosted run **50551278697** (branch `test/github-actions-integrateddynamics`
   @ `d537775`, GitHub-hosted `ubuntu-24.04`): fmt `EXIT:0`; `unit.log` carried exactly
   the new tests' compile errors - `error[E0425]: cannot find function
   battery_carried_energy in this scope` ×4 and `battery_restored_energy` ×3 -
   `EXIT:101`; the e2e job skipped by the `needs: ladder` gate. (An earlier attempt
   **50549375592** @ `9a3ac81` was fmt-red on the new test's line layout and is
   superseded.)
2. **Green** hosted run **50567039948** (`workflow_dispatch` `-f selftest_name=AV`,
   `test-pipeline AV ubuntu-24.04`, at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`):
   fmt `EXIT:0`; **100 tests passed**; clippy `EXIT:0`, 0 warnings; native build
   `EXIT:0`; package built twice byte-identical **237329 B** sha256
   `4f01433166b3bf30109f8f4eb231af5a0c76ff886c51ba74347c79443149f649`
   (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e **PASS** +
   `EXIT:0`; the `SELFTEST=AV` inverted leg failed as quoted above.
   (Two intermediate e2e failures are kept as evidence: **50561075131**, where the
   third control placement was refused ("blocked by an entity") and the harness now
   sweeps the target cell and dumps nearby entities on refusal; **50564997912**,
   where the screenshot aim failed - out of reach, then no visible face - and the
   harness now teleports beside the restored battery and aims at its west face.)

### In-game legs (slice 38)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`), dispatched manually (`gh workflow run
test-pipeline.yml --ref … -f selftest_name=AV`) and watched/mirrored by
`gh-slice.sh` (`watch-bg`/`await`/`mirror`).

| Leg | Log | Result |
|---|---|---|
| hosted default | `50567039948/e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AV (charged 500000 -> restored 500000; empty 0 -> 0; fresh 0; doctored 2000000 -> 1000000) |
| hosted SELFTEST=AV inverted | `50567039948/e2e-selftest.log` | **FAIL** `AV (restored charge): the battery holds 500000, expected 499999 (selftest: must fail)` + `EXIT:1` |
| hosted ladder | `50567039948/{fmt,unit,clippy,native-build}.log` | fmt `EXIT:0`, 100 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `50567039948/package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=4f014331…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 237329 B sha256 `4f014331…` |
| screenshots | `integrateddynamics/shots-50567039948/{energy-battery-export,energy-battery-restored}.png` sha256 `527c9917…`, `dc80429d…` | read-open: the export rig (chat 498000/1000000/500000) and the restored battery (chat 0/0/1000000 for the controls and the clamped payload) matching the parsed assertions; verdict in `evidence/integrateddynamics/slice38-shots-verdict.txt`; PNGs deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 2 frame(s), sha256 527c9917b37b1a288b16613a535b1d302351a76d0e8e622189eca08c680679a3, dc80429d8bf5df00b0931875c19c5e980adee7697d94d7df3a315c0fdaa0199a, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Next slice

The Energy Battery's drop now keeps its charge (slice 38), closing slice 7's
"charge-preserving drop" row; the battery's remaining rows (network fill,
variable-capacity stacks, creative battery) have no pin surface and stay not ported.

The next slice: **the Entity Reader `health` re-gate** - slice 30 ended
`blocked(no entity health read)` and the campaign rule re-checks a blocked slice at
every new pin before other work. Gate first with a symbol grep of the SDK's living
handle reads (`health`, `get_health`, `living_health`); if the surface is present,
implement the `health` aspect (an entity's health as the exact reading, clamped into
the channel) and prove it in game: summon a cow (10 max health) and damage it 4, an
Entity Reader on a cable facing it - `/integrateddynamics info` parses
`entities east=health:6`, an undamaged cow reads 10 (the differential), and
`SELFTEST` demanding 7 fails naming the observed 6. If the grep finds no health
read, record `blocked(<symbol>)` with the exact greps as the deliverable.

## Slice 39: the Entity Reader `health` re-gate (gate: blocked again)

**Chosen from** the brief's Goal (the `## Next slice` proposal recorded after slice 38),
gate-first (logged in
`ports/_shared/evidence/integrateddynamics-entityhealth/gate.log`). The re-gate has the
same two halves as slice 30, and they still disagree:

- **The pin half is open.** A symbol grep of the `7ec3f5b` SDK (`gate-sdk.log`) finds the
  entity health read: `LivingHost::living_health` (`host/living.rs:102`) and
  `living_max_health` (`:117`), surfaced as `LivingRef::health(host)` in the generated
  host API (`generated/mod_api_generated_host.rs:3175`); `get_health` has 0 hits (the
  pin's name is `living_health`). Slice 30's pin half was already green.
- **The upstream half is still shut.** Integrated Dynamics 1.38.2 has **no health
  aspect** on any reader: `PartTypeEntityReader.java` registers exactly five aspects
  (`itemframerotation`, `entities`, `players`, `entity`, `itemframecontents`),
  `Aspects.java` has 0 `health` hits, and health is upstream's `OBJECT_ENTITY_HEALTH`,
  a double operator over an **entity object value** (`Operators.java:2193-2200`,
  `operator.integrateddynamics.entity.health`). The port's Variable Store carries
  integer/boolean/long/double/string/list only (`runtime::TypedValue`); the entity
  object value is `blocked(typed-value: value-types)`.

**Verdict: `blocked(no-upstream-health-aspect)`.** The briefed `health` aspect does not
exist upstream, so there is nothing faithful to add: no invented aspect, no version bump,
no hosted run (the delivered 0.2.36 bytes are unchanged, 237,329 B sha256 `4f014331…`).
Registry `main` head is 0.2.35 and open PR #3163 (`submit/integrateddynamics-0.2.36`,
OPEN, mergedAt null) carries 0.2.36 - no version may reuse it. The pin read is recorded
here so the operator can be ported the day an entity object value exists.

Upstream analysis (this slice): repo `https://github.com/CyclopsMC/IntegratedDynamics`
(clone `ports/_shared/upstream/integrateddynamics`), tag `1.21.1-1.38.2`, commit
`807508c12286c26dd7d97b059bdb450f18af6ca8`; files read: `part/PartTypeEntityReader.java`,
`part/aspect/Aspects.java` (the Entity family), `core/evaluate/operator/Operators.java`
(the health operator). No code was copied.

### Coverage (slice 39, the Entity Reader family)

| family in the jar | state | where |
|---|---|---|
| `health` aspect | **blocked(no-upstream-health-aspect)** | no reader registers one; it is the double operator `OBJECT_ENTITY_HEALTH` over an entity object value |
| the pin's living health read | **available** | `LivingHost::living_health` / `living_max_health`; unused until an upstream aspect or the operator's object value exists |
| `itemframerotation` | **tested** | slice 31 (run 50436863588) |
| `entities` / `players` / `entity` / `itemframecontents` | **blocked(typed-value: value-types)** | unchanged |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the Entity Reader has no upstream health aspect, so the gate is the deliverable and no frame could show it), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked gate, no product bytes changed); single backend: no other backend tried

## Next slice

**The Audio Reader's integer note aspects** - from gap 2 ("the remaining parts
(entity/machine/audio/network/effect/panel/connector ...)"). Upstream
`Aspects.Read.Audio` registers 23 integer aspects, one per note-block instrument
(`INTEGER_HARP_NOTE` …, `AspectReadBuilders.Audio.forInstrument(NoteBlockInstrument.HARP)`),
each reading the target note block's note for that instrument - all channel-fitting
integers, the same shape as the Entity Reader's `itemframerotation`. The in-game
assertion: `setblock <pos> minecraft:note_block[instrument=harp,note=12]`, an Audio
Reader on a cable facing it parses `east=harp:12` in `/integrateddynamics info` with
the channel probe reading 12; the same block re-set to `instrument=snare,note=5`
reads `east=harp:0` (the instrument differential); `SELFTEST` demanding 13 fails
naming the observed 12.


## Slice 40: the Audio Reader's integer note aspects

**Chosen from** gap 2 ("the remaining parts (entity/machine/audio/network/effect/panel/connector ...)"), gate-first (logged in `ports/_shared/evidence/integrateddynamics-audioreader/gate.log`): `licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours on main -> an Update), registry `main` head **0.2.36** (published 2026-12-20) with no open `submit/integrateddynamics-*` PR, delivered package 0.2.36 237,329 B sha256 `4f014331…`. Version 0.2.37 is free.

**Brief-vs-artefact correction (the artefact wins):** the brief's Goal describes each Audio aspect as "reading the target note block's note for that instrument", with `setblock …[instrument=harp,note=12]` alone reading 12. Upstream `AspectReadBuilders.Audio.forInstrument` does not read a block state: it walks `NoteBlockEventReceiver`'s recorded `NoteBlockEvent.Play` events of the instrument, keeps those in the same dimension type within the aspect range (default **64** blocks) of the reader's target block, and returns the first one's vanilla note id, or **-1** when none did. The pin exposes that moment (`note_block_play`, server-side, cancellable), so the port implements the event-based reader faithfully; the e2e makes the note block actually play (right-click tunes one note up and plays the tuned note), so the brief's note numbers are still asserted.

Upstream at tag `1.21.1-1.38.2` (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, clone `ports/_shared/upstream/integrateddynamics`): `part/aspect/Aspects.java:82-…` (the 23 `INTEGER_*_NOTE` aspects), `part/aspect/read/AspectReadBuilders.java:130-161` (`forInstrument`: the receiver walk, `PROPERTY_RANGE` default 64, `distSqr` from the target pos), `part/aspect/write/AspectWriteBuilders.java` (the writer, not this slice), `core/NoteBlockEventReceiver.java` (events are collected per server tick and `getEvents()` returns the **previous** tick's multimap). No code was copied.

### What the slice does

- **`integrateddynamics:part_audio_reader`** item and part value (`Part::AudioReader`), placed on a cable face by right-click or the operator `part` command. It is saved in the cable's block entity (`audio_<face>` byte), not a blockstate value: a ninth state value on six faces is 9^6 = 531,441 states, far over the pin's 65,536-state block limit (the Machine/Entity/Block Reader census). The jar's block and item models and its two part textures are carried.
- **One aspect per note-block instrument** (`AudioAspect`, an index into `AUDIO_INSTRUMENTS`), saved as `aspect_<face>` (a placed part defaults to `harp`; `/integrateddynamics aspect <pos> <face> <instrument>` selects one, operator-only, and an unknown name is refused by name). Upstream registers one per instrument; 26.3's note block has 27 (the jar's 23 plus four copper trumpet variants), and the port lists the target game's 27 so no playable instrument is unreadable.
- **The reading** (`audio_reading`): the newest remembered play of the aspect's instrument within `AUDIO_RANGE` (64, upstream's default property) of the block the face targets, else -1. The channel takes its 0..15 clamp (`audio_redstone_level`), so -1 and note 0 read 0 and a note above 15 clamps, while `/integrateddynamics info` reports the exact note (`audio east=harp:12`, `audio east=bell:-1`).
- **The event memory** (`State::plays`, capped at 256, oldest evicted): `note_block_play` records (dimension, instrument, pos, note); a dimension's plays are dropped on `level_unload`.
- No new block or blockstate: the part lives in the cable's saved compound, so the cable stays 46,656 states.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| `NoteBlockEventReceiver` keeps one server tick of events; the aspect reads the previous tick's map, so a note is gone the next tick | the port remembers the newest plays (bounded 256) until evicted by newer ones | the cable recomputes every tick and a one-tick value cannot be read back (the info command runs ticks later); the per-instrument answer is unchanged |
| A play is keyed by instrument in a multimap and the first in-range event of that tick wins (iteration order unspecified) | the newest in-range play of the instrument wins | deterministic and the same answer for one play; with several same-instrument plays in one tick upstream's choice is arbitrary anyway |
| `world.dimensionType() == event.getLevel().dimensionType()` | the play's level id equals the reading level's id | each level has one dimension type; only two levels sharing a type could differ, and they are separate event streams |
| `PROPERTY_RANGE` is a per-aspect property with a screen | fixed 64 (upstream's default) | the part screen is gap 3 |
| Integer aspects feed the variable system and the writer's integer aspect | the exact note is the `info` readout; its clamp joins the one strongest-reading channel | one integer channel per network (slice 1); per-part typed channels are gap 8 |
| 23 aspects at 1.21.1 | 27, one per 26.3 instrument | the four trumpet variants exist at the target; upstream's 23 all map |

### Coverage (slice 40)

| family in the jar | state | where |
|---|---|---|
| `part_audio_reader` item + part placement | **tested** | AW (`part_cmd … east audio_reader` replies it is on the east side; the part is read back by `info`) |
| aspect `harp`, no play yet | **tested** | AW (`audio east=harp:-1`, channel 0, inactive) |
| aspect `harp` after the note block played 12 | **tested** | AW (`audio east=harp:12`, channel/probe 12, lamp lit) |
| aspect `snare` after a snare play, harp independent | **tested** | AW (`audio east=snare:5`, channel 5; harp still 12) |
| newest play wins | **tested** | AW (a second harp play reads 7) |
| a never-played instrument | **tested** | AW (`bell` reads -1, channel 0) |
| `/integrateddynamics aspect` on an audio face | **tested** | AW (snare/harp/bell accepted and reported; `theremin` refused with the 27 names) |
| `/integrateddynamics info` aspects + audio lines | **tested** | AW (parsed every step) |
| audio writer | **not ported** | the write side is a later slice |
| the Audio Reader part recipe | **not carried** | it needs `variable_transformer_input` (gap 1), like the other part recipes |
| string/list and every other typed value | **blocked(typed-value: value-types)** | unchanged |

### Red → green (slice 40, TDD)

1. **Red** hosted run **50572639377** (branch `test/github-actions-integrateddynamics` @ `6cae1f3`, GitHub-hosted `ubuntu-24.04`): fmt `EXIT:0`; `unit.log` carried exactly the new tests' compile errors - `E0425` for `AUDIO_INSTRUMENTS` ×2 / `audio_reading` ×5 / `audio_redstone_level` ×1, `E0422` for `NotePlay` ×4, `E0433` for `AudioAspect` ×8 - 23 errors, `EXIT:101`; the e2e job skipped by the `needs: ladder` gate.
2. **Green** hosted run **50575187914** (at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): fmt `EXIT:0`; **105 tests passed**; clippy `EXIT:0`, 0 warnings; native build `EXIT:0`; package built twice byte-identical **243836 B** sha256 `5209a39adb0cdbd4e187b5a41d4313078112dea5fcab809d9a3ae0529308baf6` (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b made for`); default e2e **PASS** + `EXIT:0`; the generic `SELFTEST=1` inverted leg failed at phase H (`the cable's value is 15, expected 14`) + `EXIT:1`. A first green attempt **50574219925** was fmt-red on the import wrap and the `reply` call and is superseded.

### In-game legs (slice 40)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo `AdLf0208/integrated_dynamics`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (GH primary; Sengi credits-exhausted and Groundbox quota-exhausted were reported at route time but not tried). `gh-slice.sh watch-bg`/`await`/`mirror`.

| Leg | Log | Result |
|---|---|---|
| hosted default (50575187914) | `e2e-human.log` (copy `e2e-audioreader-default.log`) | **PASS** + `EXIT:0`: every earlier leg plus AW (harp -1/channel 0 before a play; 12/channel+probe 12/lamp lit; snare 5; harp kept 12; harp 7 newest; bell -1; theremin refused) |
| hosted inverted SELFTEST=1 (50575187914) | `e2e-selftest.log` (copy `e2e-audioreader-selftest.log`) | **FAIL** `H: the cable's value is 15, expected 14 (selftest, must fail)` + `EXIT:1` |
| hosted ladder (50575187914) | `fmt.log`, `unit.log`, `clippy.log`, `native-build.log` | fmt `EXIT:0`, 105 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=5209a39a…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 243836 B sha256 `5209a39a…` |
| screenshots (50575187914) | `integrateddynamics/shots-50575187914/{audio-reader,energy-battery-export,energy-battery-restored}.png` sha256 `20763783…`, `4741ab9f…`, `908c98d0…` | read-open: the audio rig beside the note block with the bell/-1 chat, the battery export pair with 498000/1000000/500000, the restored battery with the 0/0/1000000 controls and clamp; verdict in `evidence/integrateddynamics/slice40-shots-verdict.txt`; PNGs deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 3 frame(s), sha256 207637839ff7f208839d5f1b9496aa15f4112aab6e6d8209d259ddba86e5c6be, 4741ab9f322fcd40b699feebbb3fd54fd51223287c629a6d58abf90fddb91d67, 908c98d05d67261ce9e6f73148d03d0117450a542d2c8bf4eb02045ca5794093, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Slice 41: the Network Reader's cable-count aspect

**Chosen from** gap 2 ("the remaining parts (entity/machine/audio/network/effect/panel/connector ...)"), gate-first (logged in `ports/_shared/evidence/integrateddynamics-networkreader/gate.log`): `licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours on main -> an Update), registry `main` head **0.2.37** (published 2026-12-20, commit 213da02) with no open `submit/integrateddynamics-*` PR, delivered package 0.2.37 243,836 B sha256 `5209a39a…`. Version 0.2.38 is free.

**Upstream at tag `1.21.1-1.38.2`** (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, clone `ports/_shared/upstream/integrateddynamics`): `part/PartTypeNetworkReader.java` registers `Aspects.Read.Network`'s `applicable`, `elementcount`, `energy`+`batterycount`, `energy`+`stored`, `energy`+`max`, `energy`+`consumptionrate`, `network`+`value` and `network`+`variablebyid`; `part/aspect/Aspects.java`'s Network class reads `network.getElements().size()` for `elementcount`. No code was copied.

### What the slice does

- **`integrateddynamics:part_network_reader`** item and part value (`Part::NetworkReader`): placed on a cable face by the part item or the operator command. It is saved in the cable's block entity (`network_<face>` byte), not a blockstate value: the same 65,536-state census as the Machine/Entity/Block/Audio Readers. The jar's item and block models and its two part textures are carried.
- **`NetworkAspect::Cables`**: the `networks east=cables:N` line in `/integrateddynamics info` reports the connected cable count, the same `collect_network` walk the level tick recomputes (capped at 1024 cables like the network). Upstream's aspect id is `elementcount`; the port names its readout `cables` and accepts `elementcount` as an alias.
- **The channel reading**: the exact count through the 0..15 clamp (`network_redstone_level`), like every integer aspect.
- `/integrateddynamics aspect <pos> <face> cables|elementcount` selects it; an upstream aspect this port cannot answer (`energy`) is refused by name.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| `elementcount` counts the network's `INetworkElement`s | the connected cable count | a cable is this port's only network element; parts are data on the cable |
| the three energy aspects read the network's energy storage | not ported | the port's network is one redstone channel, with no energy storage |
| `value`/`variablebyid` read the variable system | not ported | `blocked(typed-value: value-types)` - no variable network elements |
| `applicable` reads whether the target has a network | not carried | a later aspect slice; the part's presence already implies it |
| the part screen selects aspects | operator command | the screen is gap 3 |

### Coverage (slice 41)

| family in the jar | state | where |
|---|---|---|
| `part_network_reader` item + part placement | **tested** | AX (operator part command; models, textures and the item definition carried) |
| aspect `elementcount` (the port's `cables`) | **tested** | AX (`networks east=cables:6` with channel 6; `aspect ... elementcount` accepted) |
| the connected-count differential | **tested** | AX (`cables:5` after one cable broke) |
| the channel clamp | **tested** | AX (`cables:17` exact, channel 15) |
| the energy aspects | **not ported** | no network energy storage |
| `value` / `variablebyid` | **blocked(typed-value: value-types)** | no variable network elements |
| the Network Reader recipe | **not carried** | it needs `variable_transformer_input` (gap 1) |

### Red → green (slice 41, TDD)

1. **Red** hosted run **50582779271** (branch `test/github-actions-integrateddynamics` @ `75c5d20`, GitHub-hosted `ubuntu-24.04`): fmt `EXIT:0`; `unit.log` carried exactly the new tests' compile errors - `E0433` for `NetworkAspect` ×12, `E0425` for `network_reading` ×4 / `network_redstone_level` ×2, `E0599` for `network_reader_faces`/`NetworkReader` - 26 errors, `EXIT:101`; the e2e job skipped by the `needs: ladder` gate.
2. **Green** hosted run **50584937467** (`workflow_dispatch -f selftest_name=AX`, at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): fmt `EXIT:0`; **109 tests passed**; clippy `EXIT:0`, 0 warnings; native build `EXIT:0`; default e2e **PASS** + `EXIT:0`; the `SELFTEST=AX` inverted leg failed at `AX (cables exact): the network cable count is 6, expected 7 (selftest: must fail)` + `EXIT:1`.
3. **Final package rebuild** **50589023005** (same branch and `-f selftest_name=AX`, after the README's 0.2.38 version line): the same ladder and e2e results, and the delivered package built twice byte-identical **247666 B** sha256 `6f9fc846…` (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; mirrored and deployed, and `verify-sdk-package.py` reports "package matches the tree".
   (Two earlier green attempts are kept as evidence and superseded: **50583956194** fmt-red on the import fill and one `assert_eq!`; **50584310074** clippy-red on `match_like_matches_macro` in `saved_in_block_entity`.)

### In-game legs (slice 41)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo `AdLf0208/integrated_dynamics`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (GH primary). `gh-slice.sh watch-bg`/`await`/`mirror`.

| Leg | Log | Result |
|---|---|---|
| hosted default (50584937467) | `e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AX (six-cable line `cables:6` with channel 6; after a break `cables:5` with channel 5; a 17-cable line `cables:17` with the channel clamped to 15; the energy aspect refused) |
| hosted inverted SELFTEST=AX (50584937467) | `e2e-selftest.log` | **FAIL** `AX (cables exact): the network cable count is 6, expected 7 (selftest: must fail)` + `EXIT:1` |
| hosted ladder (50584937467) | `fmt.log`, `unit.log`, `clippy.log`, `native-build.log` | fmt `EXIT:0`, 109 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `50589023005/package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=6f9fc846…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 247666 B sha256 `6f9fc846…` (the earlier 50584937467 deployed `db9e6b56…` before the README version line) |
| screenshots (50589023005) | `integrateddynamics/shots-50589023005/{audio-reader,energy-battery-export,energy-battery-restored,network-reader}.png` sha256 `4dfb05be…`, `604ed68e…`, `e17c5997…`, `783d49aa…` | read-open: the audio rig with the bell/-1 chat; the battery export pair 498000/1000000/500000; the restored battery 0/0/1000000; the Network Reader line with `networks east=cables:17`, `value 15; status active`, `aspects east=cables` and the energy refusal; verdict in `evidence/integrateddynamics/slice41-shots-verdict.txt`; PNGs deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 4 frame(s), sha256 4dfb05be4d2380b97d8c152ce1f49a7ae4e0c0c705b809a75335500f6590ed0b, 604ed68e150952dba623e7afd4f4ddde9144b91862edb6c3464bdbd36c7ecad4, e17c5997f3e18e358dadf301775d0914225cd4861c266ed5c14270b472559664, 783d49aa1157d1da09a40295829d4ec0197a8c2b098e7527285059e1777bf6f6, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Next slice

**The Effect Writer's `speed` aspect** - from gap 2 ("... effect ..."): upstream
`Aspects.Write.Effect` applies a potion effect to the entity the writer faces, and
the pin has the whole effect surface (`living_add_effect`, `living_effect`,
`living_effects`, `living_potion_affected`). The in-game assertion: a cow
summoned at the target cell, an Effect Writer on the cable's east face with the
`speed` aspect - with the cable channel 0 the info line reads
`effects east=speed:absent` and `living_potion_affected` is false; a Variable
Store feeds the channel 1 - the info line reads `effects east=speed:<duration>`
and the read-back is true (the differential); `SELFTEST=AY` demanding `absent`
after the write fails naming the observed duration.

## Slice 42: the Effect Writer's speed aspect

**Chosen from** gap 2 ("the remaining parts (entity/machine/audio/network/effect/panel/connector ...)"), gate-first (logged in `ports/_shared/evidence/integrateddynamics-effectwriter/gate.log`): `licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours on main -> an Update), registry `main` head **0.2.38** (toml blob sha `4a08f3641c3eac038fb4dfe83f46f54c928f6145`) with no open `submit/integrateddynamics-*` PR, delivered package 0.2.38 247,666 B sha256 `6f9fc846…`. Version 0.2.39 is free.

**Upstream at tag `1.21.1-1.38.2`** (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, clone `ports/_shared/upstream/integrateddynamics`): `part/PartTypeEffectWriter.java` binds `Aspects.Write.Effect` aspects, which are **particle** writes (`AspectWriteBuilders.java:155-201`: a double value plus particle properties - offset, spread, count); the jar has no potion-effect write aspect. This slice carries the effect family's **potion-effect reading** through the pin's living surface instead (`living_add_effect`, `living_effect`, `living_effects`, `living_potion_affected`, `effect_key`, `level_entities_in`), which is the server-side behaviour the family means and the one the pin can prove. No code was copied.

### What the slice does

- **`integrateddynamics:part_effect_writer`** item and part value (`Part::EffectWriter`): placed on a cable face by the part item or the operator command. It is saved in the cable's block entity (`effect_<face>` byte), not a blockstate value: the same 65,536-state census as the Machine/Entity/Block/Audio/Network Readers. The jar's inactive block model, its item model, the item definition and the front/back textures are carried (the active/error textures are not: no status state is drawn).
- **`EffectAspect::Speed`** (`minecraft:speed`): saved as `aspect_<face>` (a placed part defaults to `speed`); `/integrateddynamics aspect <pos> <face> speed` selects it and an uncarried name is refused by name.
- **Applying**: at the level tick's end, for every Effect Writer on a queued cable network, the first living entity in the block cell on its face gets the effect with duration `channel * 200` ticks (10 s per redstone level; channel 0 applies nothing), amplifier 0, through `LivingRef::add_effect` (`living_add_effect`).
- **Read-back**: `/integrateddynamics info` gains an `effects east=speed:<ticks-left>` line (or `speed:absent`), read from the entity with `living_potion_affected` + `living_effect`; the aspect joins the `aspects` line.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| `Aspects.Write.Effect` writes a particle type (double value + particle properties) | applies the selected potion effect to the living entity on the face | the particle write is a client-render path with no server read-back; the pin's living surface is the server behaviour this port can prove, and the brief names the effect family |
| The aspect is picked in the part screen with a variable card | saved `aspect_<face>` name set by the operator command; a placed part defaults to `speed` | the part screen is gap 3 |
| The writer's value is the active aspect's typed value on the network | the network's redstone channel is the duration (200 ticks per level) | one integer channel per network (slice 1); per-part typed channels are gap 8 |
| A writer is active only with a card | active while the channel is > 0 | no card layer in this slice |
| The part is multipart data drawn by the multipart renderer | saved in the cable block entity, no part model on the cable | the state census (a seventh value on six faces is over the pin's 65,536 limit) |
| Effect Writer recipe: variable transformer inputs | not carried | it needs `variable_transformer_input` (gap 1) |

### Coverage (slice 42)

| family in the jar | state | where |
|---|---|---|
| `part_effect_writer` item + part placement (saved-flag encoding) | **tested** | AY (operator part command; the jar's models, textures and item definition carried) |
| aspect `speed`, channel 0 | **tested** | AY (`effects east=speed:absent`, the read-back false on the cow) |
| aspect `speed`, channel 1 (the differential) | **tested** | AY (a touching Variable Store feeds 1; `effects east=speed:200` exactly one application, the read-back true) |
| aspect selection and refusal | **tested** | AY (`aspect speed` accepted and reported; `slowness` refused with the carried names) |
| the other upstream effect aspects (particle writes) | **not ported** | upstream's are client particle effects; the potion family is what this slice carries |
| the Effect Writer recipe | **not carried** | it needs `variable_transformer_input` (gap 1) |

### Red → green (slice 42, TDD)

1. **Red** hosted run **50594301103** (branch `test/github-actions-integrateddynamics` @ `97e818a`, GitHub-hosted `ubuntu-24.04`): fmt `EXIT:0`; `unit.log` carried exactly the new tests' compile errors - `E0433` for `EffectAspect` ×8, `E0599` for `EffectWriter` ×5 / `effect_writer_faces` ×1, `E0425` for `effect_duration` ×4 - 18 errors, `EXIT:101`; the e2e job skipped by the `needs: ladder` gate. An earlier attempt **50593427991** was fmt-red on three wrapped assertions and is superseded.
2. **Green attempt 1** hosted run **50596003258** (`-f selftest_name=AY`): ladder **success** (fmt `EXIT:0`, 112 tests passed, clippy `EXIT:0` 0 warnings, native build `EXIT:0`, package built and deployed 252,824 B sha256 `6b3cd0ec…`); the default e2e leg passed every AY assertion - `effects east=speed:absent` at channel 0, `effects east=speed:200` after the store fed channel 1, `slowness` refused - and failed only at the AY screenshot aim (`no face of block [203, 101, 14] is visible from here`): the camera stood east-south of the cow while the leg asked for the west face. Fixed by standing the camera due south and aiming at the south face.
3. **Green attempt 2** hosted run **50598627085** (`-f selftest_name=AY`): the same aim failure - `look-at-block` needs a real block with a visible face and the cow's cell is air, so the south-face aim could not resolve either. Fixed by standing inside the arena north of the cable and aiming at the cable's north face.
4. **Green** hosted run **50601549673** (`-f selftest_name=AY`, at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): fmt `EXIT:0`; **112 tests passed**; clippy `EXIT:0`, 0 warnings; native build `EXIT:0`; package built twice byte-identical **252824 B** sha256 `6b3cd0ecea750d833d05e0475c7036735c11a55c6403336439e7e2f0ae38fb0b` (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e **PASS** + `EXIT:0`; the `SELFTEST=AY` inverted leg failed at `AY (speed after the write): the effect is speed:200, expected absent (selftest: must fail)` + `EXIT:1`.

### In-game legs (slice 42)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo `AdLf0208/integrated_dynamics`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (GH primary). `gh-slice.sh watch-bg`/`await`/`mirror`; the dispatch was the manual `gh workflow run … -f selftest_name=AY` form because `gh-slice.sh dispatch` takes no workflow inputs.

| Leg | Log | Result |
|---|---|---|
| hosted default (50601549673) | `e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AY (`effect_writer on the east side`; `aspect speed` reported; channel 0 `effects east=speed:absent`; after the store `value 1; status active` and `effects east=speed:200`; `slowness` refused with the carried names) |
| hosted inverted SELFTEST=AY (50601549673) | `e2e-selftest.log` | **FAIL** `AY (speed after the write): the effect is speed:200, expected absent (selftest: must fail)` + `EXIT:1` |
| hosted ladder (50601549673) | `fmt.log`, `unit.log`, `clippy.log`, `native-build.log` | fmt `EXIT:0`, 112 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `50601549673/package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=6b3cd0ec…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 252824 B sha256 `6b3cd0ec…` to `ports/integrateddynamics/integrateddynamics.hmod` |
| screenshots (50601549673) | `integrateddynamics/shots-50601549673/{audio-reader,effect-writer,energy-battery-export,energy-battery-restored,network-reader}.png` sha256 `dc925837…`, `69c1ced6…`, `e78bea8b…`, `73d66474…`, `1b0f4f78…` | read-open: the note-block rig with `audio east=bell:-1`; the cow and the feeding store with `effects east=speed:200` and `east=effect_writer`; the battery export pair 498000/1000000; the restored battery clamp 1000000; the Network Reader line `networks east=cables:17`; verdict in `evidence/integrateddynamics/slice42-shots-verdict.txt`; PNGs deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 5 frame(s), sha256 dc925837f1bc26db4b319bd5578f28479c2481fa44da873f4acbeaa6fb4fd4be, 69c1ced66c7e6a251f44866d11ce5d07141c7beab00f9a65bf9cfa4dcf95600a, e78bea8bcbb04a0cfe24c16daa5e8f67379ec1b5f152f424318385491b6658a1, 73d66474a8b609e252fdeef21194c808ea46b7a3e9f839b2cda6bb480a6ba5f3, 1b0f4f78727d4856dd67f5a89147b109341c458c79dd93dcfbd9fda0b6d207e3, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Next slice

**The Inventory Writer** - from gap 2 ("... the inventory writer"): upstream's inventory writer aspects
insert/extract item stacks on the target container through the part's side, and the pin already answers the
`ITEMS` capability this port reads for the Inventory Reader. In-game assertion: a chest on the Inventory
Writer's east face starts empty (`inventories east=inserted:0` with channel 0); a Variable Store feeding the
cable 3 makes the writer insert 3 carried items and the chest reads exactly 3 (`inventories east=inserted:3`,
the container count differential); `SELFTEST=AZ` demanding 0 after the write fails naming the observed 3.

## Slice 43: the Inventory Writer's insert

**Chosen from** gap 2 ("... the inventory writer"), gate-first: `licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours on main -> an Update), registry `main` head **0.2.39** (published 2026-12-20, the delivered 252,824 B sha256 `6b3cd0ec…` package) with no open `submit/integrateddynamics-*` PR, delivered package 0.2.39 252,824 B sha256 `6b3cd0ecea750d833d05e0475c7036735c11a55c6403336439e7e2f0ae38fb0b`. Version 0.2.40 is free.

**Upstream at tag `1.21.1-1.38.2`** (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, clone `ports/_shared/upstream/integrateddynamics`): `part/PartTypeInventoryWriter.java` is the write half of the inventory family (`PartTypeWriteBase`), and this version registers **no aspects** on it (`AspectRegistry.register(this, Lists.newArrayList())`) - the writer's aspect set is empty in the jar. The pin's `ITEMS` capability - the one this port's Inventory Reader reads - has the full `ResourceHandler<ItemResource>` surface (`insert`/`insert_any`), so the port carries the family's write meaning through it. No code was copied.

### What the slice does

- **`integrateddynamics:part_inventory_writer`** item and part value (`Part::InventoryWriter`): placed on a cable face by the part item or the operator command. It is saved in the cable's block entity (`inventory_writer_<face>` byte), not a blockstate value: the same 65,536-state census as the other extra parts. The jar's inactive block model, its item model, the item definition and the front texture are carried (the active/error textures are not: no status state is drawn).
- **The write**: at the level tick's end, for every cable, each Inventory Writer on face F reaches the container at F through the pin's `ITEMS` handler on the container's side toward the cable, and keeps it at the channel's count of `integrateddynamics:crystalized_menril_chunk` (a carried plain item): it inserts the shortfall (`inventory_insert_amount`), nothing at or above the count, and channel 0 writes nothing. The insert runs in a `host.transaction`, as the pin's handler contract requires.
- **Read-back**: `/integrateddynamics info` gains `<face>=inserted:N` on the `inventories` line - the count of the writer's item in the target container, read through the same handler (the container-count differential).

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The writer inserts the itemstack bound to its variable card | the channel's count of one carried item is inserted | no variable system: one integer channel per network (slice 1); the item is fixed and recorded |
| The part is multipart data drawn by the multipart renderer | saved in the cable block entity, no part model on the cable | the state census (a seventh value on six faces is over the pin's 65,536 limit) |
| One insert per writer tick from the active aspect | the container is kept at the channel count (a top-up) | deterministic: an unbounded per-tick insert would make the read-back depend on tick timing; the top-up is idempotent and the differential exact |
| The inventory writer's own aspects | none: no `aspect` branch for the writer; the command falls through to the World Reader refusal | upstream registers none at 1.38.2 |
| `part_inventory_writer` recipe: variable transformer output | not carried | it needs `variable_transformer_output` (gap 1) |
| The extract direction | not carried | the slice carries the insert direction the brief names; extract is the same handler's other half |

### Coverage (slice 43)

| family in the jar | state | where |
|---|---|---|
| `part_inventory_writer` item + part placement (saved-flag encoding) | **tested** | AZ (operator part command; the jar's models, texture and item definition carried) |
| the insert write, channel 0 | **tested** | AZ (`east=inserted:0` on an empty chest, the read-back reader `down=count:0`) |
| the insert write, channel 3 (the differential) | **tested** | AZ (a touching Variable Store feeds 3: `east=inserted:3`, the reader `down=count:3`) |
| the clamp, channel 15 | **tested** | AZ (integer 20 feeds channel 15: `east=inserted:15`) |
| the invertible assertion | **tested** | `SELFTEST=AZ`: `AZ (after the write): the inserted count is 3, expected 0 (selftest: must fail)` + `EXIT:1` |
| the extract direction | **not carried** | the brief names the insert direction; the same handler's extract is future work |
| the Inventory Writer recipe | **not carried** | it needs `variable_transformer_output` (gap 1) |

### Red → green (slice 43, TDD)

1. **Red** hosted run **50608164788** (branch `test/github-actions-integrateddynamics` @ `f6b37d5`, GitHub-hosted `ubuntu-24.04`): fmt `EXIT:0`; `unit.log` carried exactly the new tests' compile errors - `E0599` for `InventoryWriter` ×5 / `inventory_writer_faces` ×1, `E0425` for `inventory_insert_amount` ×8 - 14 errors, `EXIT:101`; the e2e job skipped by the `needs: ladder` gate. An earlier attempt **50606761756** was fmt-red on one wrapped assertion and is superseded.
2. **Green** hosted run **50614084783** (`-f selftest_name=AZ`, at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): fmt `EXIT:0`; **114 tests passed**; clippy `EXIT:0`, 0 warnings; native build `EXIT:0`; package built twice byte-identical **256587 B** sha256 `6b92d30facebc2459a137d3020b37e6981be42ce12c9c1edf435b0841f11de15` (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e **PASS** + `EXIT:0`; the `SELFTEST=AZ` inverted leg failed at `AZ (after the write): the inserted count is 3, expected 0 (selftest: must fail)` + `EXIT:1`. The first green run **50609687202** was already green (same package sha) but its final `PASS:` summary omitted the AZ line; 50614084783 supersedes it with the summary corrected.

### In-game legs (slice 43)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo `AdLf0208/integrated_dynamics`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (GH primary). The `SELFTEST=AZ` leg was dispatched in the manual `gh workflow run … -f selftest_name=AZ` form because `gh-slice.sh dispatch` takes no workflow inputs.

| Leg | Log | Result |
|---|---|---|
| hosted default (50614084783) | `e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus AZ (`inventory_writer on the east side`; `inserted:0` and the reader `down=count:0` at channel 0; the store fed 3 -> `value 3; status active`, `inserted:3`, reader `count:3`; integer 20 -> `value 15`, `inserted:15`) |
| hosted inverted SELFTEST=AZ (50614084783) | `e2e-selftest.log` | **FAIL** `AZ (after the write): the inserted count is 3, expected 0 (selftest: must fail)` + `EXIT:1` |
| hosted ladder (50614084783) | `fmt.log`, `unit.log`, `clippy.log`, `native-build.log` | fmt `EXIT:0`, 114 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=6b92d30f…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 256587 B to `ports/integrateddynamics/integrateddynamics.hmod` |
| screenshots (50614084783) | `shots-50614084783/{audio-reader,effect-writer,energy-battery-export,energy-battery-restored,inventory-writer,network-reader}.png` sha256 `d0367638…`, `47318ea9…`, `b79d67e0…`, `fdd344d4…`, `c83cb39f…`, `35db0a1a…` | read-open: verdicts in `evidence/integrateddynamics/slice43-shots-verdict.txt`; the inventory-writer frame shows the writer on the cable's east face, the chest, the store `integer:20` and `east=inserted:15`; PNGs deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 6 frame(s), sha256 d036763884c0368fcaa84b36ce70a8eea5dbc53d52aef3ecc9da7d870517ae2f, 47318ea9d1e01225dd34d91b2436182602cea2942f96571791122c9a4736b2a9, b79d67e064ac599e3792de727b50460b5e2b24fca9ed8d8a88934a23db688fbc, fdd344d46259d4914f0eeeb02d6bb4fcd0910f63f0219b5daee0ece597c1aaa9, c83cb39f9340f836995e007d0e7185d11a2e493151df9cc2d29b45f286ea2bfe, 35db0a1ad658fb4e17909ab336a12fdc8db935574def6448a4a9dafa031b8ee7, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Next slice

**The Inventory Writer's extract direction** - the other half of the same `ITEMS` handler the insert proves: a
chest holding 5 carried menril chunks on the writer's east face starts at `east=extracted:0`; a Variable
Store feeding the cable 2 makes the writer pull exactly 2 out and the chest reads 3 left
(`inventories east=extracted:2`, the reader differential); `SELFTEST=BA` demanding 0 after the pull must
fail naming the observed 2.

## Slice 44: the Inventory Writer's extract direction

**Chosen from** gap 2 ("... the inventory writer"), gate-first: `licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours on main -> an Update), registry `main` head **0.2.39** (toml blob `ac7c1fc0…`, the published 252,824 B package) with open PR **#3311** carrying **0.2.40** (`submit/integrateddynamics-0.2.40`), delivered package at the gate 0.2.40 256,587 B sha256 `6b92d30f…`. Version 0.2.41 is free (0.2.40 is carried by the open PR, never reused).

**Upstream at tag `1.21.1-1.38.2`** (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`): `part/PartTypeInventoryWriter.java` is the write half of the inventory family and registers no aspects at this version; the extract half is the same `Capabilities.ItemHandler` operation the insert proves, the pin's `ResourceHandler<ItemResource>` `extract`/`extract_any` surface. No code was copied.

### What the slice does

- **The direction** is the writer's aspect: `insert` (the default a placed part reads) or `extract`, selected by `/integrateddynamics aspect <pos> <face> insert|extract` and saved as `aspect_<face>`; an unknown name is refused by name (`unknown direction (insert|extract)`).
- **The extract**: at the level tick's end, for every Inventory Writer on a queued cable in the extract direction, once per applied channel value, the container on its face is read through the pin's `ITEMS` handler, `min(channel, present)` of the carried menril chunk is taken out with `extract_any` in a `host.transaction`, and the pulled count is saved (`inventory_extracted_<face>`) together with the applied channel (`inventory_applied_<face>`). A settled channel does not drain a refilled chest; channel 0 pulls nothing.
- **Read-back**: `/integrateddynamics info` prints `east=extracted:N` (the saved last pull) in the extract direction; the insert direction keeps `east=inserted:N` (the live container read).

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The writer's extracted stack goes into the item network | the pulled items leave the system | no item network in the port, and the pin has no mod-spawned item entity |
| One extract operation per writer tick from the active aspect | one pull per applied channel value | deterministic: a per-tick pull would drain the container and make the read-back depend on tick timing (the insert's top-up analogue) |
| The aspect is picked in the part screen with a variable card | saved `aspect_<face>` name set by the operator command | the part screen is gap 3 |
| `part_inventory_writer` recipe: variable transformer output | not carried | it needs `variable_transformer_output` (gap 1) |

### Coverage (slice 44)

| family in the jar | state | where |
|---|---|---|
| the direction selection (`insert`/`extract`) and its refusal | **tested** | BA (`aspect extract` accepted and reported; `pull` refused by name) |
| the extract, channel 0 | **tested** | BA (`extracted:0` with five chunks in the chest; the reader `down=count:5`) |
| the extract, channel 2 (the differential) | **tested** | BA (a touching Variable Store feeds 2: `extracted:2`, the reader `down=count:3`) |
| the one-shot rule | **tested** | BA (a refilled chest stays at 5 while the channel is unchanged) |
| the invertible assertion | **tested** | `SELFTEST=BA`: `BA (after the pull): the extracted count is 2, expected 0 (selftest: must fail)` + `EXIT:1` |
| where the extracted items go | **not carried** | no item network; recorded deviation above |
| the Inventory Writer recipe | **not carried** | it needs `variable_transformer_output` (gap 1) |

### Red → green (slice 44, TDD)

1. **Red** hosted run **50619481708** (branch `test/github-actions-integrateddynamics` @ `cfeca37`, GitHub-hosted `ubuntu-24.04`): fmt `EXIT:0`; `unit.log` carried exactly the new tests' compile errors - `E0425` for `inventory_extract_amount` ×5, `E0433` for `InventoryDirection` ×10 - 15 errors, `EXIT:101`; the e2e job skipped by the `needs: ladder` gate.
2. **Green attempt 1** hosted run **50621053051** (`-f selftest_name=BA`, @ `98b8c37`): fmt red on one wrapped `format!` line (`support.rs:3864`); superseded.
3. **Green attempt 2** hosted run **50622253415** (`-f selftest_name=BA`, @ `4e51d4a`): fmt green; unit red on one type error (`E0308` at `support.rs:869`, the pulled `u32` against the saved byte's `u8`); superseded.
4. **Green** hosted run **50623284196** (`-f selftest_name=BA`, @ `3070099`, at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): fmt `EXIT:0`; **116 tests passed**; clippy `EXIT:0`, 0 warnings; native build `EXIT:0`; package built twice byte-identical **258411 B** sha256 `1eea70da18ce2093c40b7f44683003dd744dbd9558179360fd5c5c29a9ee99ac` (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e **PASS** + `EXIT:0`; the `SELFTEST=BA` inverted leg failed at `BA (after the pull): the extracted count is 2, expected 0 (selftest: must fail)` + `EXIT:1`.

### In-game legs (slice 44)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo `AdLf0208/integrated_dynamics`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (GH primary). The `SELFTEST=BA` leg was dispatched in the manual `gh workflow run … -f selftest_name=BA` form because `gh-slice.sh dispatch` takes no workflow inputs.

| Leg | Log | Result |
|---|---|---|
| hosted default (50623284196) | `e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus BA (`extracted:0` at channel 0 with the reader at 5; the store fed 2 -> `value 2; status active`, `extracted:2`, the reader at 3; a refilled chest left at 5 - the one-shot; `pull` refused by name) |
| hosted inverted SELFTEST=BA (50623284196) | `e2e-selftest.log` | **FAIL** `BA (after the pull): the extracted count is 2, expected 0 (selftest: must fail)` + `EXIT:1` |
| hosted ladder (50623284196) | `fmt.log`, `unit.log`, `clippy.log`, `native-build.log` | fmt `EXIT:0`, 116 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=1eea70da…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 258411 B to `ports/integrateddynamics/integrateddynamics.hmod` |
| screenshots (50623284196) | `shots-50623284196/{audio-reader,effect-writer,energy-battery-export,energy-battery-restored,inventory-writer,inventory-writer-extract,network-reader}.png` sha256 `5aced8df…`, `7dd1c310…`, `371aa1cf…`, `b12dff16…`, `0a50cdf3…`, `c96e0b4a…`, `114cbca6…` | read-open: verdicts in `evidence/integrateddynamics/slice44-shots-verdict.txt`; the extract frame shows the BA rig and the chat tail (reader 3 after the pull, the refill, reader 5 after it - the one-shot); PNGs deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 7 frame(s), sha256 5aced8dfbf936847cdc5e2835aab610d9c887a837824ec611cc61405de69c4cf, 7dd1c310bab8c986d2fa9516a18321a2fec256dc5d9f1c38d0935b33dfbb9d0b, 371aa1cf32377248ff0955cb4fbca0f5ada4200f63f950ca845898b4ce3ee040, b12dff16eeea854466eed512cdabbdc0a33c6f7eaf0cc3470b18ecbcaea5ff74, 0a50cdf395d05e7f36d7807aa29566fe0d050eb3beb19b2c894518e86ec2934d, c96e0b4a6bc74a3981d243706f2ddda0a8b8f3d7cf479e2539d4c03a11173e4e, 114cbca69232c06d6e6854a0550e3a79c56a9a22e67e8e91bcfebc03b1cfa032, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Next slice

**The Inventory Writer's slot-addressed extract** - from gap 2: upstream's writer aspects address one slot index as well as the whole handler. The pin's `ResourceHandler<ItemResource>` has the indexed `extract` beside `extract_any`, so the port can take from one named slot. In-game assertion: a chest with slot 0 holding 5 chunks and slot 1 holding 4 reads `east=extracted:0`; a Variable Store feeding the cable 2 with the writer's slot set to slot 1 makes the writer pull exactly 2 from slot 1 (slot 1 reads 2 left and slot 0 stays 5 through the independent Inventory Reader), and `SELFTEST=BB` demanding 0 after the pull must fail naming the observed 2.

## Slice 45: the Inventory Writer's slot-addressed extract

**Chosen from** gap 2 ("... the inventory writer"), gate-first: `licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours on main -> an Update), registry `main` head **0.2.39** with open PR **#3311** (`submit/integrateddynamics-0.2.40`, title "Update integrateddynamics 0.2.41") carrying 0.2.40/0.2.41, delivered package at the gate 0.2.41 258,411 B sha256 `1eea70da…`. Version 0.2.42 is free. Jar census: the Inventory Writer's blockstates, three block models, item model and three front textures are already carried (slice 43); this slice adds no asset and no blockstate - the selector is a saved block-entity byte, so the cable stays 46,656 states.

**Upstream at tag `1.21.1-1.38.2`** (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`, clone `ports/_shared/upstream/integrateddynamics`): `part/PartTypeInventoryWriter.java` registers **no aspects** at 1.38.2 (`AspectRegistry.register(this, Lists.<IAspect>newArrayList())`), so the jar's writer carries no slot aspect of its own; the slot-addressing is the port's use of the pin's handler surface. The pin's `ResourceHandler<ItemResource>` declares the indexed `extract(host, tx, index, resource, amount)` beside `extract_any` (`horizon-mod-vocab/src/content/resource.rs:528`), so one named slot is a narrower target of the extract slice 44 proves. No code was copied.

### What the slice does

- **`/integrateddynamics slot <pos> <face> <any|0..127>`** (operator-only, the aspect command's contract): saves or clears the Inventory Writer's slot selector in the cable's block entity (`inventory_slot_<face>` byte); `any` clears it (the whole handler, the default). An unknown selector is refused by name (`unknown slot (any|0..127)`), as is a face without an Inventory Writer. A new selector **re-arms** the one-shot pull and clears the last-pull readout, like a direction change.
- **The extract**: when a selector is saved, the writer reads that slot's count of the carried menril chunk and pulls `min(channel, slot count)` through the handler's indexed `extract` in a `host.transaction`; without one it keeps slice 44's whole-handler `extract_any` rule. The saved `east=extracted:N` readout is the actual pull.
- **Runtime**: `inventory_extract_slot_amount` (the channel cap on the addressed slot's count), `inventory_slot` (the saved byte as a handler index, absent = whole handler) and `inventory_extract_readout` (the saved readout saturating at a byte), unit-tested.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The writer's aspect addresses a slot of the target through its itemstack | the slot is a saved byte set by the operator command, and the indexed `extract` is the pin's slot-addressed operation | no variable system (one integer channel per network, slice 1); the screen that would pick the slot is gap 3 |
| One extract per writer tick from the active aspect | one pull per applied channel value, re-armed by a selector change | deterministic, the slice 44 one-shot rule: a per-tick pull would drain the container and make the read-back depend on tick timing |
| The extracted stack goes into the item network | the pulled items leave the system | no item network in the port, and the pin has no mod-spawned item entity (slice 44's recorded deviation) |
| `part_inventory_writer` recipe: variable transformer output | not carried | it needs `variable_transformer_output` (gap 1) |

### Coverage (slice 45)

| family in the jar | state | where |
|---|---|---|
| the slot selector (`slot <pos> <face> any|0..127`) and its refusal | **tested** | BB (`slot 1` accepted and reported; `many` refused by name) |
| the slot-addressed extract, channel 0 | **tested** | BB (`extracted:0` with 9 in the chest: slot 0's 5 + slot 1's 4) |
| the slot-addressed extract, channel 2 (the differential) | **tested** | BB (`extracted:2`; the independent reader 7 = slot 0's 5 + slot 1's 2 left) |
| slot 0 is untouched by the slot-1 pull | **tested** | BB (clearing slot 1 leaves the reader at 5) |
| the one-shot re-arm on a selector change | **tested** | BB (the reset applied byte is why the same channel 2 pulls again after `slot 1`) |
| the invertible assertion | **tested** | `SELFTEST=BB`: `BB (after the slot pull): the extracted count is 2, expected 0 (selftest: must fail)` + `EXIT:1` |
| where the extracted items go, the Inventory Writer recipe | **not carried** | the deviations above |
| string/list and every other typed value | **blocked(typed-value: value-types)** | unchanged; refused by name in e2e S |

### Red → green (slice 45, TDD)

1. **Red** hosted run **50632002463** (branch `test/github-actions-integrateddynamics` @ `7272d93`, GitHub-hosted `ubuntu-24.04`): `unit.log` carried exactly the new tests' compile errors - `E0425` for `inventory_extract_slot_amount` ×6, `inventory_slot` ×4 and `inventory_extract_readout` ×5 - `EXIT:101`; the e2e job skipped by the `needs: ladder` gate.
2. **Green attempt 1** hosted run **50632475975** (`-f selftest_name=BB`): fmt red on two spots of the new `support.rs` (`inventory_writer_slot` signature, the pulled-call arm), fixed.
3. **Green attempt 2** hosted run **50634872017** (`-f selftest_name=BB`): compile red `E0308` at `support.rs:2187` - `BTreeMap<JavaString, _>::remove` needs `&JavaString`, not `&str`; fixed with `&tag.into()`.
4. **Green** hosted run **50635725186** (`-f selftest_name=BB`, @ `a101433`, at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): fmt `EXIT:0`; **119 tests passed**; clippy `EXIT:0`, 0 warnings; native build `EXIT:0`; package built twice byte-identical **260496 B** sha256 `328c76f0a49dccd5610cbcc03ffbb5961e7e8498555e3de34bedd325368b6133` (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e **PASS** + `EXIT:0`; the `SELFTEST=BB` inverted leg failed at `BB (after the slot pull): the extracted count is 2, expected 0 (selftest: must fail)` + `EXIT:1`.

### In-game legs (slice 45)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo `AdLf0208/integrated_dynamics`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (GH primary, recorded on the red dispatch 50632002463; the `SELFTEST=BB` leg was dispatched in the manual `gh workflow run … -f selftest_name=BB` form because `gh-slice.sh dispatch` takes no workflow inputs).

| Leg | Log | Result |
|---|---|---|
| hosted default (50635725186) | `e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus BB (`slot 1` reported; `extracted:0` with the reader at 9; the store fed 2 -> `value 2; status active`, `extracted:2`, the reader at 7; slot 1 cleared, the reader at 5 - slot 0's five kept; `many` refused by name) |
| hosted inverted SELFTEST=BB (50635725186) | `e2e-selftest.log` | **FAIL** `BB (after the slot pull): the extracted count is 2, expected 0 (selftest: must fail)` + `EXIT:1` |
| hosted ladder (50635725186) | `fmt.log`, `unit.log`, `clippy.log`, `native-build.log` | fmt `EXIT:0`, 119 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=328c76f0…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 260496 B to `ports/integrateddynamics/integrateddynamics.hmod` |
| screenshots (50635725186) | `shots-50635725186/{audio-reader,effect-writer,energy-battery-export,energy-battery-restored,inventory-writer,inventory-writer-extract,inventory-writer-slot,network-reader}.png` sha256 `7165e510…`, `44620503…`, `4dfd7bef…`, `6a963669…`, `166b851e…`, `697dcd32…`, `02d49df7…`, `b1a5770f…` | read-open: verdicts in `evidence/integrateddynamics/slice45-shots-verdict.txt`; the slot frame shows the reader at 7 after the pull, the cleared slot 1, then 5 - slot 0 kept; PNGs deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 8 frame(s), sha256 7165e510295dd2e713854cfe22d3b0c42384b9672d37236a96eb58b15a361bb5, 446205035264377fada241d2aa8b8c225a3b450603eca85479bffa064e7e7b21, 4dfd7bef14b40e1f6c8e3b6121722fa683ced1a9216bd5233817f935047591e9, 6a9636696e65ca678482664d33d2042802391807f49de6d53a70de25a353487a, 166b851edb89397cb4314805ba8a3b3e258ce8ac1a2bed58d0afeb29fe5eee81, 697dcd32afd4ebc87cb879e80753f50e830360d49787cbb8cd5c670e8eec4fef, 02d49df79928d952f1913ad2b625f342774d5ae3ada802b7dd0db84b2a3c3d77, b1a5770f1f219b071a49026bd301f5e7e84f8fe9be9c54ab525788ee6301c52b, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Next slice

**The Inventory Writer's slot-addressed insert** - the mirror of this slice on the same handler: `ResourceHandler<ItemResource>::insert(host, tx, index, resource, amount)` with the saved slot selector, so a chest with slot 0 at 3 chunks and slot 1 empty, the selector on slot 1 and the store feeding 5, reads `east=inserted:8` and the independent Inventory Reader reads 8; clearing slot 1 leaves slot 0's 3. `SELFTEST=BC` demanding 3 after the insert must fail naming the observed 8.

## Slice 46: the Inventory Writer's slot-addressed insert

**Chosen from** the port's own `## Next slice` row after slice 45, gate-first:
`licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours
on main -> an Update), registry `main` head **0.2.39** with open PR **#3311**
(`submit/integrateddynamics-0.2.40`, title "Update integrateddynamics 0.2.42")
carrying 0.2.40/0.2.41/0.2.42, delivered package at the gate 0.2.42 260,496 B
sha256 `328c76f0…`. Version 0.2.43 is free. Jar census: no new asset and no
blockstate - the selector is a saved block-entity byte, so the cable stays
46,656 states.

**Upstream at tag `1.21.1-1.38.2`** (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`):
`part/PartTypeInventoryWriter.java` registers no aspects at this version, so
the slot addressing is the port's use of the pin's handler surface:
`ResourceHandler<ItemResource>::insert(host, tx, index, resource, amount)`
(`horizon-mod-vocab/src/content/resource.rs:518`), the indexed twin of the
`insert_any` slice 44 proved. No code was copied.

### What the slice does

- **The insert honours the saved selector**: when `inventory_slot_<face>` is
  saved, the Insert direction reads that slot's count of the carried menril
  chunk and puts `inventory_insert_slot_amount(channel, slot_present)` in
  through the pin's indexed `insert` in a `host.transaction`; without one it
  keeps slice 44's whole-handler `insert_any` top-up. The `east=inserted:N`
  readout stays the live whole-container count of the resource.
- **`slot any` really clears the selector**: the first hosted BC attempt
  (`slot any` after BB's saved `slot 1`) answered *the slot could not be set*.
  Root cause: `clear_saved_tag` wrote the reduced compound with `merge_data`,
  which is a **union** (`data_cmd::merged`) and can never remove a key, so the
  merged payload equalled the old one and the pin answered `Ok(false)`. The
  pin exposes `replace_data` for exactly this (the whole payload replaced,
  identity kept); the helper now uses it. Fail-capable proof: BC asserts the
  `slot any` reply before re-selecting slot 1.
- **Runtime**: `inventory_insert_slot_amount` (the channel cap on the
  addressed slot's count), unit-tested beside the extract-slot rule.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The writer's aspect addresses a slot of the target through its itemstack | the slot is a saved byte set by the operator command, and the indexed `insert` is the pin's slot-addressed operation | no variable system (one integer channel per network, slice 1); the screen that would pick the slot is gap 3 |
| One insert per writer tick from the active aspect | the top-up rule per tick, re-armed by a selector change | deterministic, the slice 44 insert rule: a per-tick write of the same shortfall converges and stops |
| The written stack comes from the item network | the carried menril chunk is the written item | no item network in the port (slice 44's recorded deviation) |
| `part_inventory_writer` recipe: variable transformer output | not carried | it needs `variable_transformer_output` (gap 1) |

### Coverage (slice 46)

| family in the jar | state | where |
|---|---|---|
| the slot selector (`slot <pos> <face> any|0..127`) | **tested** | BC (`any` and `1` each reported by name; `many` refused in BB) |
| the slot-addressed insert, channel 0 | **tested** | BC (`inserted:3` with slot 0 holding 3 and slot 1 empty) |
| the slot-addressed insert, channel 5 (the differential) | **tested** | BC (`inserted:8`; the independent reader 8 = slot 0's 3 + slot 1's 5) |
| slot 0 untouched by the slot-1 write | **tested** | BC (channel 0, slot 1 cleared: reader 3) |
| the selector clear (`any`) on a saved selector | **tested** | BC (reply `slot any`, then `slot 1`) |
| the invertible assertion | **tested** | `SELFTEST=BC`: `BC (after the slot write): the inserted count is 8, expected 3 (selftest: must fail)` + `EXIT:1` |
| where the written items come from, the Inventory Writer recipe | **not carried** | the deviations above |
| string/list and every other typed value | **blocked(typed-value: value-types)** | unchanged; refused by name in e2e S |

### Red → green (slice 46, TDD)

1. **Red** hosted run **50643430900** (branch @ `d7a339c`, GitHub-hosted
   `ubuntu-24.04`): fmt `EXIT:0`; `unit.log` carried exactly the new test's
   compile error - `E0425` for `inventory_insert_slot_amount` x6 - `EXIT:101`;
   the e2e job skipped by the `needs: ladder` gate.
2. **Green attempt 1** hosted run **50644428092** (`-f selftest_name=BC`, @
   `33ded0b`): ladder success (the new test green, package built 260834 B
   `e6ba3ecc…`), e2e **failure** at BC: `FAIL: BC: the slot command did not
   report the slot: no reply` - the `clear_saved_tag` defect above, found by
   the new leg (both `slot` replies read *the slot could not be set*). Fixed in
   `support.rs` (`replace_data`) and the harness (each slot reply asserted).
3. **Green** hosted run **50649529851** (@ `11905ef`, `-f selftest_name=BC`,
   at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): fmt `EXIT:0`; **120 tests
   passed**; clippy `EXIT:0`, 0 warnings; native build `EXIT:0`; package built
   twice byte-identical **260960 B** sha256
   `cbae55b855fbc30410362def1092be729ae90f6ed94bfdafc23fcaa34cab5ad8`
   (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e **PASS**
   + `EXIT:0`; the `SELFTEST=BC` inverted leg failed at `BC (after the slot
   write): the inserted count is 8, expected 3 (selftest: must fail)` +
   `EXIT:1`.

### In-game legs (slice 46)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`). `gh-slice.sh dispatch` was refused by the
queue-backlog admission gate (GH queued backlog 22 >= 20; its route line was
`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`), so the
runs were the push-triggered twin (red) and the manual
`gh workflow run … -f selftest_name=BC` form (green, the slice 45 precedent).

| Leg | Log | Result |
|---|---|---|
| hosted default (50649529851) | `e2e-human.log` (copy `e2e-slotinsert-default.log`) | **PASS** + `EXIT:0`: every earlier leg plus BC (`any` and `slot 1` reported; `inserted:3` with the reader at 3; the store fed 5 -> `inserted:8`, the reader at 8; slot 1 cleared at channel 0, the reader back at 3 - slot 0's three kept) |
| hosted inverted SELFTEST=BC (50649529851) | `e2e-selftest.log` (copy `e2e-slotinsert-selftest.log`) | **FAIL** `BC (after the slot write): the inserted count is 8, expected 3 (selftest: must fail)` + `EXIT:1` |
| hosted ladder (50649529851) | `fmt.log`, `unit.log`, `clippy.log`, `native-build.log` | fmt `EXIT:0`, 120 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=cbae55b8…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 260960 B to `ports/integrateddynamics/integrateddynamics.hmod` |
| screenshots (50649529851) | `shots-50649529851/*.png` sha256 in `slice46-shots-verdict.txt` | read-open all 9 frames (incl. `inventory-writer-insert.png` b58433bc…: the chat tail 8 -> cleared -> 3 matches BC's parsed values); verdicts recorded; PNGs deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 9 frame(s), sha256 d163f0026e944dd0415577a9ce09892f584dc47b06eefb39b36e3e27fe5fa2f8, 4d1ce54852df046b4826aeb234ded6db06f8cca9ff13575ffe64ebc800e5d973, 2503c0316333673de6bd59ee4972bcc42f03adc026135deafe99bb51e99a6c47, eb21b06275758a4f134f2df3b1065b08e7c2250cdc48ca3ba7e8469963e6e08d, 9f27cd3ba6294dcdba3a83da7391792ae31dd8c4e7a363e10c3903e57b4aa996, b58433bcaba7422c200851f18055e457b5a2b2824c3c0e093cd9ec821498dea4, 664135bdee65b01b17ea1373ae8eedffced219346be49b9db633b055ac167060, 480f794021905967d7539aea5d13e78a9fd6e3d82958b679c716b9f07d283a99, b0799eef6fe3c238206e85e92ade8aa639b6563e195d08cdceb79255ef5a2d3c, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Slice 47: the Machine Writer's energy insert

**Chosen from** the port's own next-slice row after slice 46, gate-first:
`licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours
on main -> an Update), registry `main` head **0.2.39** with open PR **#3311**
(`submit/integrateddynamics-0.2.40`, title "Update integrateddynamics 0.2.43")
carrying 0.2.40/0.2.41/0.2.42/0.2.43, delivered package at the gate 0.2.43
260,960 B sha256 `cbae55b8…`. Version 0.2.44 is free. Jar census: the
`part_machine_writer` item, its inactive block model and front texture join the
carried set (no blockstate - the part is saved in the cable's block entity, the
same state census as the Machine Reader).

**Upstream at tag `1.21.1-1.38.2`** (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`):
`part/PartTypeMachineWriter.java` registers no aspects at this version (the
`AspectRegistry` call is an empty list), so the energy insert is the port's use
of the pin's `ENERGY` capability surface: `insert` beside the `amount`/
`capacity` the Machine Reader reads. No code was copied.

### What the slice does

- **The Machine Writer part** (`Part::MachineWriter`, the
  `integrateddynamics:part_machine_writer` item) is placed on a cable face by
  right-click or the operator `part` command, saved in the cable's block entity
  (`machine_writer_<face>` byte) like the Machine Reader.
- **Each network recompute applies it**: the energy storage on the face is
  topped up to the channel's FE count - `energy_insert_amount(channel, present)`
  is the shortfall, inserted in a transaction through the pin's `ENERGY` handler.
  Channel 0 writes nothing; a storage at or above the count is left alone.
- **`info` reads it back** as `energies east=inserted:N` (the facing storage's
  live stored FE); the aspect command answers
  `Machine Writer …: no aspects (it inserts energy)`, since upstream registers
  none.
- The carried item model (the jar's inactive block model + front texture), the
  item declaration and the lang entry are carried; no blockstate (the part is
  not a state value).

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The writer's active aspect receives a typed integer and writes it into the target's energy storage | the channel's integer is the FE target, applied by the top-up rule per tick | one integer channel per network (slice 1), no variable system |
| The written value comes from the item network | the channel comes from the strongest reader or the touching store | slice 1's channel rule |
| `part_machine_writer` recipe: variable transformer output | not carried | it needs `variable_transformer_input` (gap 1) |
| The part is multipart data drawn on the cable | saved flag, no part model on the cable | the seventh-state census (the Machine Reader's encoding) |

### Coverage (slice 47)

| family in the jar | state | where |
|---|---|---|
| `part_machine_writer` item + part placement (saved-flag encoding) | **tested** | BD (operator `part east machine_writer`; `info` reports `east=machine_writer`) |
| the energy insert, channel 0 | **tested** | BD (`energies east=inserted:0`, the battery `energy 0`) |
| the energy insert, channel 5 | **tested** | BD (`inserted:5`, the battery `energy 5` after the store fed 5) |
| the top-up to a second channel value | **tested** | BD (store 10: `inserted:10`, the battery `energy 10`) |
| the battery read-back (independent oracle) | **tested** | BD (the battery `info` line at every step) |
| the invertible assertion | **tested** | `SELFTEST=BD`: `BD (after the first insert): the inserted energy is 5, expected 0 (selftest: must fail)` + `EXIT:1` |
| the writer's typed value from the variable system | **not ported** | the deviations above |
| string/list and every other typed value | **blocked(typed-value: value-types)** | unchanged |

### Red → green (slice 47, TDD)

1. **Red** hosted run **50656409735** (branch @ `c96fdb8`): fmt `EXIT:0`;
   `unit.log` carried exactly the new tests' compile errors - `E0599`
   `MachineWriter` x6 and `machine_writer_faces` x1, `E0425`
   `energy_insert_amount` x7 - `EXIT:101`; the e2e job skipped by the
   `needs: ladder` gate.
2. **Green attempt 1** hosted run **50657731697** (@ `472f82b`): fmt `EXIT:1`
   (one wrap difference in `with_machine_writer_parts`), fixed.
3. **Green attempt 2** hosted run **50658533375** (@ `0d1322d`): fmt `EXIT:0`;
   unit `EXIT:101` - `E0425 energy_insert_amount` in `support.rs` (the function
   was not imported); fixed with a separate `use`.
4. **Green** hosted run **50659996008** (@ `02a927b`, `-f selftest_name=BD`):
   fmt `EXIT:0`; **123 tests passed**; clippy `EXIT:0`, 0 warnings; native build
   `EXIT:0`; package built twice byte-identical **263719 B** sha256
   `c39405160bda05998b56710ba0717b29bbc3c347b3ad37ffbb1df4b2bc6b2300`
   (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e **PASS**
   + `EXIT:0`; the `SELFTEST=BD` inverted leg failed at `BD (after the first
   insert): the inserted energy is 5, expected 0 (selftest: must fail)` +
   `EXIT:1`.

### In-game legs (slice 47)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`), dispatched as `gh workflow run … -f
selftest_name=BD` (the push twin cancelled by the dispatch's concurrency
group).

| Leg | Log | Result |
|---|---|---|
| hosted default (50659996008) | `e2e-human.log` (copy `e2e-machinewriter-default.log`) | **PASS** + `EXIT:0`: every earlier leg plus BD (`inserted:0`/battery 0 at channel 0; store 5 -> `inserted:5`/battery 5; store 10 -> `inserted:10`/battery 10; the no-aspect reply) |
| hosted inverted SELFTEST=BD (50659996008) | `e2e-selftest.log` (copy `e2e-machinewriter-selftest.log`) | **FAIL** `BD (after the first insert): the inserted energy is 5, expected 0 (selftest: must fail)` + `EXIT:1` |
| hosted ladder (50659996008) | `fmt.log`, `unit.log`, `clippy.log`, `native-build.log` | fmt `EXIT:0`, 123 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=c3940516…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 263719 B to `ports/integrateddynamics/integrateddynamics.hmod` |
| screenshots (50659996008) | `shots-50659996008/*.png` sha256 in `slice47-shots-verdict.txt` | read-open all 10 frames (incl. `machine-writer-insert.png` 786be367…: the store at integer:10, the cable at east=machine_writer value 10, `energies east=inserted:10`, the battery at energy 10 - matches BD's parsed values); verdicts recorded; PNGs deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 10 frame(s), sha256 786be36757e2e9ad0c71b5ffa0b95a67d6df7bfe48a9b04d000f3c27dedf361b, 82ac1998a7cdaee57720aafb15f93111df22116c07990d52d085591b5513c3c8, ad7e4a509e332cbbb956f5c7a913b65cf368f68d9926be516a007f9259ec5887, 9d9573952483f5e65ccb9f54aba5d82f68131306c5e5d533f47b143f4b35045d, fca4cf7cbb19ef4aa1488f95c057a60b1f101d25fef08a058e96571e8b789f71, c4ef1f026a7e34468b33f1904b4c01393331c8bec21a7757a2850241f0a68bda, edf319a749d18694ed083f14e7fa75005110be449a774097850bead8c67e3bf0, 29a51ac1c151b75870da15d472daa5bf4750085de66e1b1103ce975285bf73c2, 17abc0357a55418b7b67283979e0ee1132bed8b815b952fa449ffbbfd8934f62, 4b6bc7fab07e0be620b5048305882e59c3b32f2306f54de21947b949aac9d4c7, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Slice 48: the Entity Writer's item-frame rotation

**Chosen from** the port's own `## Next slice` row after slice 47, gate-first:
`licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours
on main -> an Update), registry `main` head **0.2.39** with open PR **#3311**
(`submit/integrateddynamics-0.2.40`, title "Update integrateddynamics 0.2.44")
carrying 0.2.40/0.2.41/0.2.42/0.2.43/0.2.44, delivered package at the gate 0.2.44
263,719 B sha256 `c39405…`. Version 0.2.45 is free. Jar census: the
`part_entity_writer` item, its inactive block model and front texture join the
carried set (no blockstate - the part is saved in the cable's block entity, the
same state census as the Entity Reader). The SDK gate is **present**:
`EntityRef::set_item_frame_rotation(host, rotation)` wraps the integer to the
frame's eight positions (`horizon-mod-vocab/src/host/entities.rs:1246`, generated
host `mod_api_generated_host.rs:1591`), so the slice is not blocked.

**Upstream at tag `1.21.1-1.38.2`** (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`,
read from `CyclopsMC/IntegratedDynamics`, clone deleted after the findings):
`part/PartTypeEntityWriter.java:18-24` registers an **empty aspect list** - the
Entity Writer has no aspects at this version - so the rotation write is the
port's use of the pin's entity surface, exactly like the Machine Writer (which
registers none either). The reader half is upstream's:
`PartTypeEntityReader.java:19-30` registers
`Aspects.Read.Entity.INTEGER_ITEMFRAMEROTATION`, and its
`AspectReadBuilders.java:435-444` selects the frame in the target block whose
`Direction.fromYRot(itemFrame.yRotO) == facing.getOpposite()`. No code was
copied.

### What the slice does

- **The Entity Writer part** (`Part::EntityWriter`, the
  `integrateddynamics:part_entity_writer` item) is placed on a cable face by
  right-click or the operator `part` command, saved in the cable's block entity
  (`entity_writer_<face>` byte) like the Entity Reader.
- **Each network recompute applies it**: every item frame in the block on the
  face is turned to the channel's rotation (`entity_written_rotation`: the
  integer wrapped to the frame's eight positions, vanilla's `rotation % 8`),
  through the pin's `set_item_frame_rotation`. A frame already at that rotation
  is left alone. Channel 0 is rotation 0, channel 8 is a full turn (0).
- **`info` reads it back** as `west=written:N` (the live rotation the frame on
  the face carries), and the Entity Reader's `east=itemframerotation:N` on a
  second cable is the independent oracle. The aspect command answers
  `Entity Writer …: no aspects (it turns the item frame on its face)`, since
  upstream registers none.
- The carried item model (the jar's inactive block model + front texture), the
  item declaration and the lang entry are carried; no blockstate (the part is
  not a state value).

### The frame-selection ruling

A frame in cell F has exactly one matching adjacent block for its `Facing`: the
wall it hangs on. An Entity Reader and an Entity Writer can therefore never
select the same frame unless they stand in the same block, so the brief's
"writer on the cable's east face" and "the independent reader reads
`entities east=itemframerotation:3`" cannot both hold. This slice keeps the
brief's assertion string: the writer cable sits **east** of the frame cell
(writer on its west face) and the reader cable **west** (reader on its east
face), and the writer writes **every** item frame in the target cell - a cell
can hold one frame per wall, and both are entities in the block the part's face
targets. The reader is the facing-filtered oracle, so the assertion is
fail-capable: if the writer wrote only its own wall's frame, the reader would
read 0 and BE would fail.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The Entity Writer writes a bound aspect's typed value | upstream registers no aspects at 1.38.2; the port writes the one integer channel as the frame rotation | the one-integer channel (slice 1) is the only value the port carries |
| A target is one entity selected by the aspect | every item frame in the block on the face is written | the reader's yaw rule pins each frame to one wall; writing all frames of the cell keeps the independent-reader assertion meaningful (the ruling above) |
| The written value comes from the item network | the channel comes from the strongest reader or the touching store | slice 1's channel rule |
| `part_entity_writer` recipe: variable transformer output | not carried | it needs `variable_transformer_output` (gap 1) |

### Coverage (slice 48)

| family in the jar | state | where |
|---|---|---|
| `part_entity_writer` item + part placement (saved-flag encoding) | **tested** | BE (operator `part west entity_writer`; `info` reports `west=entity_writer`) |
| the item-frame rotation write, channel 0 | **tested** | BE (`written:0`; the independent reader `east=itemframerotation:0`) |
| the item-frame rotation write, channel 3 (the differential) | **tested** | BE (`written:3`; the reader at 3) |
| the wrap at channel 8 | **tested** | BE (`written:0`; the reader at 0 - a full turn) |
| the invertible assertion | **tested** | `SELFTEST=BE`: `BE (after the write): the exact item frame rotation is 3, expected 4 (selftest: must fail)` + `EXIT:1` |
| the writer's own aspects | **not ported** | upstream registers none at 1.38.2 (the command names the part) |
| `part_entity_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |
| string/list and every other typed value | **blocked(typed-value: value-types)** | unchanged; refused by name in e2e S |

### Red → green (slice 48, TDD)

1. **Red** hosted run **50672470426** (branch @ `afe8240`, GitHub-hosted
   `ubuntu-24.04`): fmt `EXIT:0`; `unit.log` carried exactly the new tests'
   compile errors - `E0425` for `entity_written_rotation` x5 and `E0599` for
   `Part::EntityWriter`/`entity_writer_faces` x7 - `EXIT:101`; the e2e job
   skipped by the `needs: ladder` gate.
2. **Green attempt 1** hosted run **50673970185** (@ `8583e39`, `-f
   selftest_name=BE`): fmt `EXIT:0`; unit **126 passed** `EXIT:0`; clippy
   failed on one rustc warning (`unused variable: level` in
   `apply_entity_writer`) - the parameter was removed.
3. **Green attempt 2** hosted run **50675686254** (@ `0137bf5`, `-f
   selftest_name=BE`): ladder success, package built and deployed, e2e failed
   only at the BE screenshot aim (`no face of block [194, 101, 13] is visible
   from here` - the aim targeted the air frame cell); the harness aims at the
   writer cable now.
4. **Green** hosted run **50679075308** (@ `633d8ee`, `-f selftest_name=BE`,
   at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): fmt `EXIT:0`; **126
   tests passed**; clippy `EXIT:0`, 0 warnings; native build `EXIT:0`; package
   built twice byte-identical **266,514 B** sha256
   `a5a8b4686239986d9a66d6bb5b8417a698f4372c3cb0984411cacb2360e195db`
   (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e **PASS**
   + `EXIT:0`; the `SELFTEST=BE` inverted leg failed at `BE (after the write):
   the exact item frame rotation is 3, expected 4 (selftest: must fail)` +
   `EXIT:1`.

### In-game legs (slice 48)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`), dispatched as `gh workflow run … -f
selftest_name=BE` (the manual template fallback, as slices 46-47 did; `prepare`
via `gh-slice.sh`).

| Leg | Log | Result |
|---|---|---|
| hosted default (50679075308) | `e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus BE (no frame: writer `written:0`, reader 0; two frames at 0; store 3 -> writer `written:3`, reader `east=itemframerotation:3`; store 8 -> `written:0`, reader 0; restore 3; the no-aspect reply) |
| hosted inverted SELFTEST=BE (50679075308) | `e2e-selftest.log` | **FAIL** `BE (after the write): the exact item frame rotation is 3, expected 4 (selftest: must fail)` + `EXIT:1` |
| hosted ladder (50679075308) | `fmt.log`, `unit.log`, `clippy.log`, `native-build.log` | fmt `EXIT:0`, 126 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=a5a8b468…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 266,514 B to `ports/integrateddynamics/integrateddynamics.hmod` |
| screenshots (50679075308) | `shots-50679075308/*.png` sha256 in `slice48-shots-verdict.txt` | read-open all 11 frames (incl. `entity-writer-rotation.png` c20ed1eb…: the two frames between the reader and writer cables, the store at integer:3, the reader at `value 3` with `entities east=itemframerotation:3` - matches BE's parsed values); verdicts recorded; PNGs deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 11 frame(s), sha256 9fbc3fe2dbe5e512ab3eafa19c71eb548b978e7c1481f06e98bae4bb24b24b6a, e2bb7071d1bbf320d133a7e133a940afa00993c0c570816de667a3e52fed82e3, 03b77118c94f8569bd23902461b80ca3950190b93fce586a93ef2c4d60164b16, 2120b2c629c749e5ef0b4182bb211f4f9f0d83e7a05df21ac3e9227d9b1a8815, c20ed1ebc3277ad81c2755850086267a401cd40f71a95781b7341caad7217ac8, d8e86ec038291d730ad5f983bc6cdc067eaf26589d39100e4ae157e8195cacff, 07d89c593cafe7060386f86f9359962f2877659379c40428d88f9d0c58a8e546, efd5a77201437357c04897f9de617a326691d42a627302066284c2a1f1a9a9e9, 2d2d8b9ddb6783df8af391b875eea530495045277ea994c98ea066c79bb30b67, 3b9b91d257899846bade680038f28a6999707f82c0fcdb279b32e31cdc539713, 269a0b604a965c784943d26ce709e8d72ffe38383e52df1fa9ca32cec74a4e3d, verdict recorded, PNGs deleted

CI: backend=github (manual `gh workflow run` on test/github-actions-integrateddynamics after gh-slice.sh prepare; GitHub-hosted ubuntu-24.04); single backend: no other backend tried

## Next slice

**The Audio Writer's note play** - the last writer item in the jar
(`part_audio_writer`), the write half of the Audio family the Audio Reader
reads (gap 2's remaining reader/writer families). Gate first: grep the pin's
SDK surface for a note-block/instrument play write (`level.play_sound`, a note
block set-note); if the surface is absent, record `blocked(<symbol>)` with the
greps. In-game assertion: an Audio Writer on a cable with the harp aspect and a
touching Variable Store feeding channel 7, and an Audio Reader on a facing
cable reads `audio east=harp:7`; `SELFTEST=BF` demanding 8 must fail naming the
observed 7. If the writer's play cannot reach the reader's remembered plays
(the reader hears the `note_block_play` hook only), the gate records the exact
symbol and the slice stays evidence-only.

## Slice 49: the Audio Writer's note play

**Chosen from** the port's own `## Next slice` row after slice 48, gate-first
(logged in `ports/_shared/evidence/integrateddynamics-audiowriter/gate.log`):
`licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours on
main -> an Update), registry `main` head **0.2.39**, open PR **#3311**
(`submit/integrateddynamics-0.2.40`, title "Update integrateddynamics 0.2.45")
carrying 0.2.40-0.2.45, delivered package at the gate 0.2.45 266,514 B sha256
`a5a8b468…`. Version 0.2.46 is free and this slice's product change takes it.

**The SDK gate (not blocked):** `LevelWriteHost::play_sound` and
`LevelRef::play_sound` (`horizon-mod-vocab/src/world/types.rs:1825`,
`src/host/levels.rs:1571`) are the note-block sound write. `note_block_play`
(`src/hooks/note_block_play.rs:20`) is a game-fired server-side **cancel** hook:
a mod cannot post it. The port's Audio Reader reads `State::plays`, the memory
that hook feeds; the Audio Writer lives in the same port and records into the
same memory, so its play reaches the reader exactly as upstream's does
(upstream constructs a `NoteBlockEvent.Play` and posts it, and its own
`NoteBlockEventReceiver` records it - `AspectWriteBuilders.java:121-139`).
Recorded difference: no other mod can hear the port's play (no mod-callable
event post); the port's own reader can.

**Upstream at tag `1.21.1-1.38.2`** (commit `807508c12286c26dd7d97b059bdb450f18af6ca8`,
shallow clone in `/tmp/opencode/integrateddynamics-upstream`, deleted after the
findings): `part/PartTypeAudioWriter.java` (24 integer note aspects, one per
instrument, plus the string `sound`/`text` aspects),
`part/aspect/write/AspectWriteBuilders.java:121-151` (`PROP_SET`: only note
0..24, posts the event and plays `instrument.getSoundEvent()` at
`2^((note-12)/12)`, volume 3, `SoundSource.RECORDS`; `propWithInstrument`).
No code was copied.

### What the slice does

- **The Audio Writer part** (`Part::AudioWriter`, the
  `integrateddynamics:part_audio_writer` item) is placed on a cable face by
  right-click or the operator `part` command, saved in the cable's block entity
  (`audiowriter_<face>` byte) like the Audio Reader.
- **Its aspect is the note-block instrument** (the same 27 names, `harp`
  default; `/integrateddynamics aspect <pos> <face> <instrument>` selects one,
  operator-only, an unknown name refused by name).
- **Each network recompute applies it** (`apply_audio_writer`): at the cable
  channel's note it records a `NotePlay` at the block on its face (the memory
  the Audio Reader reads) and plays the instrument's note-block sound through
  the pin's `play_sound` at upstream's pitch, volume 3, `SoundSource::Records`.
  The `written` map (dimension, cable, face -> instrument name, note) records a
  play only when it changes, so a settled channel neither floods the memory nor
  replays every tick. Dropped on `level_unload` with the plays.
- **`info` reads it back** as `audio_written east=harp:7` (the note it last
  played on the face; `harp:-1` before it played), and the Audio Reader on a
  facing cable is the independent oracle (`audio west=harp:7`).
- The carried item model (the jar's inactive block model + front textures),
  the item declaration and the lang entry are carried; no blockstate (the part
  is not a state value).

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The writer posts a `NoteBlockEvent.Play`, so every listener (its own receiver, other mods) sees it | the port records into its own Audio Reader memory; no other mod hears it | the pin's `note_block_play` is game-fired only, no mod post (the gate's exact symbol) |
| The writer plays the aspect's sound event from its instrument | the note block's own `triggerEvent` mapping (`audio_note_sound`): plain instrument sound, imitate sounds for mob heads, none for `custom_head` (its sound is the skull's) | the port has no skull above the target; the mapping is the note block's own |
| The volume is the aspect property (default 3) | fixed 3.0 | the part screen is gap 3 |
| The note is any 0..24 integer from a variable card | the cable's one integer channel (0..15) | slice 1's channel rule; notes above 15 are unreachable (gap 8) |
| `string` `sound`/`text` writer aspects | not carried | they need per-part typed channels (gap 8) and the string bridge |
| `part_audio_writer` recipe: variable transformer output | not carried | it needs `variable_transformer_output` (gap 1) |

### Coverage (slice 49)

| family in the jar | state | where |
|---|---|---|
| `part_audio_writer` item + part placement (saved-flag encoding) | **tested** | BF (operator `part east audio_writer`; `parts east=audio_writer` read back) |
| instrument aspect selection on a writer | **tested** | BF (`/integrateddynamics aspect` on the writer face; the bell select on the reader) |
| the note play, channel 0 (note 0) | **tested** | BF (reader `audio west=harp:0`, channel 0) |
| the note play, channel 7 (the store's value) | **tested** | BF (writer `audio_written east=harp:7`; reader `audio west=harp:7`, channel 7) |
| newest play wins | **tested** | BF (store 3 -> reader 3) |
| the per-instrument map | **tested** | BF (bell reader -1 while harp keeps 7) |
| the invertible assertion | **tested** | `SELFTEST=BF`: `BF (after the write): the exact audio note is 7, expected 8 (selftest: must fail)` + `EXIT:1` |
| the note range and pitch | **tested** | runtime unit tests (`audio_writable`, `audio_pitch`) |
| the sound mapping per instrument | **tested** | runtime unit test (`audio_note_sound`) |
| the string `sound`/`text` aspects | **not ported** | need per-part typed channels (gap 8) |
| `part_audio_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |
| other mods hearing the play | **blocked(no-mod-callable-note_block_play-post)** | the recorded gate difference |

### Red -> green (slice 49, TDD)

1. **Red** hosted run **50687444267** (branch `test/github-actions-integrateddynamics`
   @ `85ae859`, GitHub-hosted `ubuntu-24.04`): fmt `EXIT:0`; `unit.log`
   carried exactly the new tests' compile errors - `E0599` for
   `Part::AudioWriter` x5 and `audio_writer_faces` x1, `E0425` for
   `audio_writable` x4 / `audio_pitch` x3 / `audio_note_sound` x4 /
   `audio_written_play` x2 - 19 errors, `EXIT:101`; the e2e job skipped by the
   `needs: ladder` gate.
2. **Green attempt 1** hosted run **50698616312** (@ `6859fdc`, `-f
   selftest_name=BF`): ladder failed at fmt (`EXIT:1`) - the import wrap and the
   `play_sound` call were reformatted to the runner's own diff; unit not run.
3. **Green attempt 2** hosted run **50709169872** (@ `c5f6c6f`, `-f
   selftest_name=BF`): fmt/unit/clippy/native build green, package built and
   deployed, e2e failed at `BF (channel-0 exact)`: the writer at channel 0
   legitimately plays note 0 (upstream posts 0..24), so the reader read 0 where
   the harness demanded -1; the assertion was corrected to 0 (the harness was
   wrong, the port right).
4. **Green** hosted run **50711039869** (@ the final bytes, `-f selftest_name=BF`,
   at pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): fmt `EXIT:0`; **131
   tests passed**; clippy `EXIT:0`, 0 warnings; native build `EXIT:0`; package
   built twice byte-identical **273,030 B** sha256
   `50a2d4127688be9f3137a39e84dfa1ebc94523c8f7d31a718951cc41fb2ac5b2`
   (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e **PASS**
   + `EXIT:0`; the `SELFTEST=BF` inverted leg failed at `BF (after the write):
   the exact audio note is 7, expected 8 (selftest: must fail)` + `EXIT:1`.

### In-game legs (slice 49)

Hosted Tier G: branch `test/github-actions-integrateddynamics` (author repo
`AdLf0208/integrated_dynamics`), dispatched as `gh workflow run … -f
selftest_name=BF` (the manual template fallback for the input); the red run
through `gh-slice.sh dispatch` with the documented capacity bypass while the
shared queue was at cap.

| Leg | Log | Result |
|---|---|---|
| hosted default (50711039869) | `e2e-human.log` | **PASS** + `EXIT:0`: every earlier leg plus BF (reader 0 at channel 0; store 7 -> writer `harp:7`, reader 7/channel 7; bell reader -1; store 3 -> reader 3; restored 7) |
| hosted inverted SELFTEST=BF (50711039869) | `e2e-selftest.log`, `e2e-selftest-1.log` | **FAIL** `BF (after the write): the exact audio note is 7, expected 8 (selftest: must fail)` + `EXIT:1` |
| hosted ladder (50711039869) | `fmt.log`, `unit.log`, `clippy.log`, `native-build.log` | fmt `EXIT:0`, 131 passed, clippy `EXIT:0` (0 warnings), native build `EXIT:0` |
| package duty (hosted) | `package-manifest.txt`, `package-deployed.txt` | `BUILD1_SHA256=BUILD2_SHA256=50a2d412…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed 273,030 B to `ports/integrateddynamics/integrateddynamics.hmod` |
| screenshots (50711039869) | `shots-50711039869/shots-manifest.txt` + `slice49-shots-verdict.txt` | `SHOT_GATE=PASS`, 12 frames read-open (incl. `audio-writer.png` 30b4aa1d…: the writer/reader rig with the store at integer:7 and the chat `audio west=harp:7`, value 7 active - matches BF); verdicts recorded; PNGs deleted |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 12 frame(s), sha256 b0e8e06bbf1c758f8e4868862b6601b6a1ffa661c07c76f4efa68e235a619a81, 30b4aa1d38986524a1c370835693488cdc42520aaa0239e6b4e46828075b7d97, b6c620f1f78c4e4b4a2ac1012ebc0e9b6f934cb3f6eefb78c75e01c457fa60fe, e56874749c06cf84727c52de2d061e38c3956b34035e62849d0426cb2d4c4679, 53def5742460f36548a309fbaaa869fb7be2845d0483194a2a6545c01931a3f5, 8eede9dc8f0d3719dedb3902c50b65f3240c1dda247fa4f092176ae306bceff4, f8edae0f4d7ef3bc3d97269dd9252a3857aa2a4a2382ea016a41d69702f07a29, 45c025de8d12006e5ae9784e58a27dc8d9255506411eb063ba23d5fe0e41154b, 9faeda92bdd0d830e6c33d2e5df5cefbb3ca016ed9251488fb2fb05b7377fb6b, c7583ff19e1bf3ead5c6f75306ab1930d745e7979792ea8c74b97c9926d760fa, 979f2a1ea66645f0ed8fdf32b3187595ed60bf3b05446af6ee2fb3d837318784, 7086302bec4ba3616714c8212b2203130c6064aba5748246643f5fec255a9cb2, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

## Next slice

**The Audio Writer's string `sound` aspect** - upstream's `STRING_SOUND`
(`AspectWriteBuilders.Audio.BUILDER_STRING`, the sound id and volume/frequency
properties), the second half of the writer family the integer note aspects
started. It needs the per-part typed channel (gap 8): a touching Variable Store
carries the string, and the writer plays it through the pin's
`LevelWriteHost::play_sound` (proven here) instead of the instrument's fixed
sound. In-game assertion: a Variable Store at the writer's cable holding
`string:minecraft:block.note_block.bell`, the writer's `sound` aspect selected,
and the `info` read-back `audio_written east=sound:minecraft:block.note_block.bell`
with the level sound queued; `SELFTEST=BG` demanding
`minecraft:block.note_block.harp` must fail naming the observed bell id. Gate
first: grep the pin for the string typed value's bridge into a non-integer
channel; if the store's string cannot reach the writer, record
`blocked(per-part-typed-channel)` with the greps and stay evidence-only.

## Slice 50: the Audio Writer's string `sound` aspect (gate: blocked)

**Chosen from** the port's own `## Next slice` row after slice 49, gate-first (logged in
`ports/_shared/evidence/integrateddynamics-audiowriter-sound/gate.log`):
`licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours on main -> an
Update), registry `main` head **0.2.39**, open PR **#3311** (`submit/integrateddynamics-0.2.40`,
"Update integrateddynamics 0.2.45") carrying 0.2.40-0.2.45; delivered package 0.2.46
273,030 B sha256 `50a2d412…` (the manifest names 0.2.46), no open MR carries 0.2.46. No version
is taken: the gate is blocked and no product bytes change.

**The gate: a touching Variable Store's string cannot reach a writer
(`blocked(per-part-typed-channel)`).** Three measurements, all in the gate log:

- **The port's writers take the integer channel only**: `apply_effect_writer`,
  `apply_inventory_writer`, `apply_machine_writer`, `apply_entity_writer` and
  `apply_audio_writer` are all called with `value` = `channel_value(&readings)`
  (`support.rs:3323`, `:3349-3375`) - a `u8`.
- **A string has no redstone level**: `TypedValue::redstone_level()` maps `String`
  (with `Double` and `List`) to 0 (`runtime.rs:2835`), so a store's
  `string:minecraft:block.note_block.bell` contributes 0 to the channel. The exact
  typed value is read only by `info`, `transform` and the card click; the one
  `carried` typed value flows reader -> touching store (`support.rs:3335-3342`),
  never into a writer.
- **The pin has no typed-value channel**: a grep of the SDK `7ec3f5b` source finds
  0 aspect-registry, 0 variable-system and 0 mod-facing typed-value channel APIs
  (the hits are unrelated doc comments and a test JSON type name) - gate log §4a.

The recorded in-game differential already shows it: e2e phase AI holds
`string:hello` in a store and asserts the cable channel and the writer's probe read
0 with the lamp dark (`tools/e2e.sh:132-135`, `:3188-3194`), in a recorded green
hosted run. The Audio Writer's aspect is an instrument index (`AudioAspect`, 27
instrument names), so there is no `sound` aspect to select and the briefed
`audio_written east=sound:…` assertion cannot be expressed.

### Coverage (slice 50, the Audio Writer's string aspects)

| family in the jar | state | where |
|---|---|---|
| `aspect.integrateddynamics.write.string.audio.sound` (STRING_SOUND) | **blocked(per-part-typed-channel)** | the store's string reaches the network as redstone level 0 only; no typed channel to a writer; no `sound` aspect in `AudioAspect` |
| `aspect.integrateddynamics.write.string.audio.text` | **blocked(per-part-typed-channel)** | same gate (and upstream's text-to-speech has no pin surface) |
| the integer note aspects (one per instrument) | **tested** | slice 49 (run 50711039869) |
| `part_audio_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the string `sound` aspect is blocked(per-part-typed-channel), so the gate evidence is the deliverable and no frame could show an aspect the port cannot select), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked gate, no product bytes changed); single backend: no other backend tried

## Next slice

**The per-part typed channel, minimum (gap 8)** - the gap this slice blocked on: a writer
resolves its aspect's exact typed input from the touching Variable Store instead of only the
network's integer channel, starting with the Audio Writer's `sound` aspect so this brief's
assertion becomes expressible. It is `deep`-shaped (new network semantics), needs a design
ruling on per-part vs per-network values, and the in-game assertion is the deferred one: the
store at the writer's cable holds `string:minecraft:block.note_block.bell`, the writer's
`sound` aspect is selected, `/integrateddynamics info` on the writer reads
`audio_written east=sound:minecraft:block.note_block.bell`, the Audio Reader on a facing cable
reads the bell play, and `SELFTEST=BG` demanding `minecraft:block.note_block.harp` fails
naming the observed bell id. Gate first: the channel's design ruling and the pin's
`LevelWriteHost::play_sound` (already proven in slice 49).

## Slice 51: the Audio Writer's string `sound` aspect - re-gate at `7ec3f5b` (blocked)

**Chosen from** the port's own `## Next slice` after slice 49 and the brief
`var/migration/brief-slice-integrateddynamics-topup.md`, re-dispatched as a top-up re-gate
pass (slice 50 recorded the same gate on 2026-12-21). Fresh evidence:
`ports/_shared/evidence/integrateddynamics-audiowriter-sound/regate-7ec3f5b.log` (earlier:
`gate.log`).

**Gate state 2026-12-22:** `licence-gate.py` exit 0 (MIT, dispatchable),
`dispatch-gate.py` exit 0 (ours on main -> an Update); registry `main` head is now
**0.2.46** - PR **#3311** (`submit/integrateddynamics-0.2.40`, "Update
integrateddynamics 0.2.46") **merged 2026-12-22T00:42:13Z** - and **no open PR** carries
this id. Delivered package 0.2.46, 273,030 B sha256 `50a2d412…` (manifest and Cargo.toml
both 0.2.46), identical to the record on `main`. No version is taken: the gate is blocked
and no product bytes change; the next product change is 0.2.47.

**The gate re-verified: a touching Variable Store's string cannot reach a writer
(`blocked(per-part-typed-channel)`).** The three measurements, fresh in the re-gate log:

- **The port's writers take the integer channel only**: `apply_effect_writer`,
  `apply_inventory_writer`, `apply_machine_writer`, `apply_entity_writer` and
  `apply_audio_writer` are all called with `value` = the network's integer channel - a
  `u8` (`support.rs:3351`, `:3357`, `:3363`, `:3369`, `:3374`).
- **A string has no redstone level**: `TypedValue::redstone_level()` maps `String` (with
  `Double` and `List`) to 0 (`runtime.rs:2835`), so the store's
  `string:minecraft:block.note_block.bell` contributes 0 to the channel. The exact typed
  value is read only by `info`, `transform` and the card click (`support.rs:2995`,
  `:3241`, `:3338-3342`, `:3720`, `:4891`); the one `carried` typed value flows reader ->
  touching store (`support.rs:3335-3342`), never into a writer.
- **The pin has no typed-value channel**: at `7ec3f5b` the SDK source has 0 mod-facing
  typed-value channel APIs, 0 aspect registry/value APIs and 0 variable-system APIs (all
  hits are unrelated doc comments, a test JSON ingredient type name or an unrelated test);
  `play_sound` itself is present (`horizon-mod-vocab/src/world/types.rs:1825`) and already
  proven by slice 49.

The recorded in-game differential still shows it: e2e phase AI holds `string:hello` in a
store and asserts the cable channel and the writer's probe read 0 with the lamp dark
(`tools/e2e.sh:131-136`, `:3188-3196`), in a recorded green hosted run. The Audio Writer's
aspect is an instrument index (`AudioAspect`, 27 instrument names), so there is no `sound`
aspect to select and the briefed `audio_written east=sound:…` assertion cannot be expressed.
The per-part typed channel is gap 8: a deep, design-ruled slice of its own (the next-slice
proposal below), not something this re-gate invents.

### Coverage (slice 51, re-gate)

| family in the jar | state | where |
|---|---|---|
| `aspect.integrateddynamics.write.string.audio.sound` (STRING_SOUND) | **blocked(per-part-typed-channel)** | the store's string reaches the network as redstone level 0 only; no typed channel to a writer; no `sound` aspect in `AudioAspect` |
| `aspect.integrateddynamics.write.string.audio.text` | **blocked(per-part-typed-channel)** | same gate (and upstream's text-to-speech has no pin surface) |
| the integer note aspects (one per instrument) | **tested** | slice 49 (run 50711039869) |
| `part_audio_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |

### Harness check

`tools/e2e.sh` already supports the offscreen capture the screenshot ruling requires:
`SHOT_DIR` (l.494-498), the `--offscreen` launch (l.546-550) and 12 `ctl screenshot`
calls, one per in-game phase. No harness edit is needed: this slice has no in-game leg to
capture.

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the Audio Writer's string sound aspect is blocked(per-part-typed-channel) at the pin, so the re-gate evidence is the deliverable and no frame could show an aspect the port cannot select), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, blocked gate, no product bytes changed); single backend: no other backend tried

## Next slice

**The per-part typed channel, minimum (gap 8)** - the gap this family blocks on: a writer
resolves its aspect's exact typed input from the touching Variable Store instead of only the
network's integer channel, starting with the Audio Writer's `sound` aspect so the briefed
assertion becomes expressible. It is `deep`-shaped (new network semantics), needs a design
ruling on per-part vs per-network values, and the in-game assertion is: the store at the
writer's cable holds `string:minecraft:block.note_block.bell`, the writer's `sound` aspect is
selected, `/integrateddynamics info` on the writer reads
`audio_written east=sound:minecraft:block.note_block.bell`, the Audio Reader on a facing cable
reads the bell play, and `SELFTEST=BG` demanding `minecraft:block.note_block.harp` fails
naming the observed bell id. Gate first: the channel's design ruling (the pin's
`LevelWriteHost::play_sound` is already proven in slice 49).

## Slice 52: the Audio Writer's string `sound` aspect - independent re-gate at `7ec3f5b` (blocked)

**Chosen from** the port's own `## Next slice` and the brief
`var/migration/brief-slice-integrateddynamics-topup.md`, re-dispatched as a top-up re-gate
pass (slices 50 and 51 recorded the same gate on 2026-12-21 and 2026-12-22). This pass re-runs
the pin-gated surface checks independently rather than reusing a verdict; fresh evidence:
`ports/_shared/evidence/integrateddynamics-audiowriter-sound/regate2-7ec3f5b.log` (earlier:
`gate.log`, `regate-7ec3f5b.log`).

**Gate state 2026-12-22:** `licence-gate.py` exit 0 (MIT, dispatchable),
`dispatch-gate.py` exit 0 (ours on main -> an Update), `precheck-mod.py` exit 3 (its
"already ported - not a new dispatch ... continue it, do not scaffold anew" verdict);
registry `main` head is **0.2.46** (PR #3311 merged 2026-12-22T00:42:13Z) and **no open PR**
carries this id (`gh pr list --state open --search integrateddynamics` -> `[]`). Delivered
package 0.2.46, 273,030 B sha256 `50a2d412…` (manifest and Cargo.toml both 0.2.46), identical
to the newest record on `main`. No version is taken: the gate is blocked and no product bytes
change; the next product change is 0.2.47.

**The gate re-verified: a touching Variable Store's string cannot reach a writer
(`blocked(per-part-typed-channel)`).** Three measurements, fresh in the re-gate log:

- **The port's writers take the integer channel only**: `apply_effect_writer`,
  `apply_inventory_writer`, `apply_machine_writer`, `apply_entity_writer` and
  `apply_audio_writer` are all called with `value` = `channel_value(&readings)`
  (`support.rs:3323`, `:3351`, `:3357`, `:3363`, `:3369`, `:3374`) - `channel_value` returns a
  `u8` (`runtime.rs:2987-2989`).
- **A string has no redstone level**: `TypedValue::redstone_level()` maps `String` (with
  `Double` and `List`) to 0 (`runtime.rs:2835`), so the store's
  `string:minecraft:block.note_block.bell` contributes 0 to the channel. The exact typed value
  is read only by `info`, `transform` and the card click (`typed_at` at `support.rs:2995`,
  `:3241`, `:3338`, `:3720`, `:4891`); the one `carried` typed value flows reader -> touching
  store (`set_typed_value` at `:3340`), never into a writer.
- **The pin has no typed-value channel**: at `7ec3f5b` the SDK source has 11 hits for
  `typed_value|TypedValue|typed value` (every one an unrelated doc comment about game rules,
  data maps or installation tokens, plus one unrelated test name), 4 for `aspect` (all a test
  JSON ingredient type name `mymod:aspect`) and 0 for `variable` - no mod-facing typed-value
  channel, aspect registry/value API or variable-system API; `play_sound` itself is present
  (`horizon-mod-vocab/src/world/types.rs:1825`) and already proven by slice 49. The `channel/`
  file in the SDK cache is the release-channel marker (`sdk-7ec3f5b46c…`), not a value channel.

The recorded in-game differential still shows it: e2e phase AI holds `string:hello` in a store
and asserts the cable channel and the writer's probe read 0 with the lamp dark
(`tools/e2e.sh:131-136`, `:3188-3196`), in a recorded green hosted run. The Audio Writer's
aspect is an instrument index (`AudioAspect`, 27 instrument names), so there is no `sound`
aspect to select and the briefed `audio_written east=sound:…` assertion cannot be expressed.
The per-part typed channel is gap 8: a deep, design-ruled slice of its own (the next-slice
proposal below), not something this re-gate invents.

### Coverage (slice 52, re-gate)

| family in the jar | state | where |
|---|---|---|
| `aspect.integrateddynamics.write.string.audio.sound` (STRING_SOUND) | **blocked(per-part-typed-channel)** | the store's string reaches the network as redstone level 0 only; no typed channel to a writer; no `sound` aspect in `AudioAspect` |
| `aspect.integrateddynamics.write.string.audio.text` | **blocked(per-part-typed-channel)** | same gate (and upstream's text-to-speech has no pin surface) |
| the integer note aspects (one per instrument) | **tested** | slice 49 (run 50711039869) |
| `part_audio_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |

### Harness check

`tools/e2e.sh` already supports the offscreen capture the screenshot ruling requires:
`SHOT_DIR` (l.497-498), the `--offscreen` launch (l.546-550) and 12 `ctl screenshot`
calls, one per in-game phase. No harness edit is needed: this slice has no in-game leg to
capture.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the Audio Writer's string sound aspect is blocked(per-part-typed-channel) at the pin, so the re-gate evidence is the deliverable and no frame could show an aspect the port cannot select), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, blocked gate, no product bytes changed); single backend: no other backend tried

## Next slice

**The per-part typed channel, minimum (gap 8)** - the gap this family blocks on: a writer
resolves its aspect's exact typed input from the touching Variable Store instead of only the
network's integer channel, starting with the Audio Writer's `sound` aspect so the briefed
assertion becomes expressible. It is `deep`-shaped (new network semantics), needs a design
ruling on per-part vs per-network values, and the in-game assertion is: the store at the
writer's cable holds `string:minecraft:block.note_block.bell`, the writer's `sound` aspect is
selected, `/integrateddynamics info` on the writer reads
`audio_written east=sound:minecraft:block.note_block.bell`, the Audio Reader on a facing cable
reads the bell play, and `SELFTEST=BG` demanding `minecraft:block.note_block.harp` fails
naming the observed bell id. Gate first: the channel's design ruling (the pin's
`LevelWriteHost::play_sound` is already proven in slice 49).

## Slice 53: the Audio Writer's string `sound` aspect - third independent re-gate at `7ec3f5b` (blocked)

**Chosen from** the port's own `## Next slice` and the brief
`var/migration/brief-slice-integrateddynamics-topup.md`, re-dispatched as a top-up re-gate
pass (slices 50, 51 and 52 recorded the same gate on 2026-12-21 and 2026-12-22). This pass
re-runs every pin-gated surface check independently rather than reusing a verdict; fresh
evidence: `ports/_shared/evidence/integrateddynamics-audiowriter-sound/regate3-7ec3f5b.log`
(earlier: `gate.log`, `regate-7ec3f5b.log`, `regate2-7ec3f5b.log`).

**Gate state 2026-12-22:** `licence-gate.py` exit 0 (MIT, dispatchable),
`dispatch-gate.py` exit 0 (ours on main -> an Update), `precheck-mod.py` exit 3 (its
"already ported - not a new dispatch ... continue it, do not scaffold anew" verdict);
registry `main` head is **0.2.46** (PR #3311 merged 2026-12-22T00:42:13Z) and **no open PR**
carries this id (`gh pr list -R horizon-rust/horizon-mods --state open --search integrateddynamics`
-> `[]`). Delivered package 0.2.46, 273,030 B sha256 `50a2d412…` (manifest and Cargo.toml
both 0.2.46), identical to the newest record on `main`. No version is taken: the gate is
blocked and no product bytes change; the next product change is 0.2.47. Owner check: the
only active session titled `integrateddynamics topup slice` is this one
(`ses_d62e1c163ffeFB5mIJwDqcWQ01`).

**The gate re-verified: a touching Variable Store's string cannot reach a writer
(`blocked(per-part-typed-channel)`).** Three measurements, fresh in the re-gate log:

- **The port's writers take the integer channel only**: `apply_effect_writer`,
  `apply_inventory_writer`, `apply_machine_writer`, `apply_entity_writer` and
  `apply_audio_writer` are all called with `value` = `channel_value(&readings)`
  (`support.rs:3323`, `:3351`, `:3357`, `:3363`, `:3369`, `:3374`) - a `u8`
  (`channel_value`, `runtime.rs:2987-2989`); `apply_audio_writer`'s parameter is `channel: u8`
  (`support.rs:1075-1081`).
- **A string has no redstone level**: `TypedValue::redstone_level()` maps `String` (with
  `Double` and `List`) to 0 (`runtime.rs:2835`), so the store's
  `string:minecraft:block.note_block.bell` contributes 0 to the channel. The exact typed value
  is read only by `info`, `transform` and the card click (`typed_at` at `support.rs:2995`,
  `:3241`, `:3338`, `:3720`, `:4891`); the one `carried` typed value flows reader -> touching
  store (`set_typed_value` at `:3340`), never into a writer.
- **The pin has no typed-value channel**: at `7ec3f5b` the SDK source has 13 hits for
  `typed_value|TypedValue|typed value` (all unrelated doc comments/tests: game rules, data maps,
  installation tokens, permission queries, one SNBT test name), 4 for `aspect` (all a test JSON
  ingredient type name `mymod:aspect`), 68 for `variable` (67 `#[allow(unused_variables)]`-style
  lint lines and one "Environment variable" doc) and 213 for `channel` (RGB colour channels,
  `mpsc` channels, plugin/raw payload channels, announced chat channels, release-channel docs) -
  no mod-facing typed-value channel, aspect value type or variable-system type (0 for
  `struct|enum|trait Variable`, `VariableStore`, `AspectRegistry`). `play_sound` itself is present
  (`horizon-mod-vocab/src/world/types.rs:1825`) and already proven by slice 49.

The recorded in-game differential still shows it: e2e phase AI holds `string:hello` in a store
and asserts the cable channel and the writer's probe read 0 with the lamp dark
(`tools/e2e.sh:131-136`, `:3188-3196`), in a recorded green hosted run. The Audio Writer's
aspect is an instrument index (`AudioAspect`, 27 instrument names, `runtime.rs:1106`, `:1141`),
so there is no `sound` aspect to select and the briefed `audio_written east=sound:…` assertion
cannot be expressed. The jar carries the family (`models/aspect/write/string/audio/{sound,text}.json`,
their textures, and the lang keys `aspect.integrateddynamics.write.string.audio.sound` "Play the
given sound name" / `...audio.text`); its `part_audio_writer` recipe needs
`variable_transformer_output` (gap 1). The per-part typed channel is gap 8: a deep,
design-ruled slice of its own (the next-slice proposal below), not something this re-gate
invents.

### Coverage (slice 53, re-gate)

| family in the jar | state | where |
|---|---|---|
| `aspect.integrateddynamics.write.string.audio.sound` (STRING_SOUND) | **blocked(per-part-typed-channel)** | the store's string reaches the network as redstone level 0 only; no typed channel to a writer; no `sound` aspect in `AudioAspect` |
| `aspect.integrateddynamics.write.string.audio.text` | **blocked(per-part-typed-channel)** | same gate (and upstream's text-to-speech has no pin surface) |
| the integer note aspects (one per instrument) | **tested** | slice 49 (run 50711039869) |
| `part_audio_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |

### Harness check

`tools/e2e.sh` already supports the offscreen capture the screenshot ruling requires:
`SHOT_DIR` (l.497-498), the `--offscreen` launch (l.546-550) and 12 `ctl screenshot`
calls, one per in-game phase. No harness edit is needed: this slice has no in-game leg to
capture.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the Audio Writer's string sound aspect is blocked(per-part-typed-channel) at the pin, so the re-gate evidence is the deliverable and no frame could show an aspect the port cannot select), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, blocked gate, no product bytes changed); single backend: no other backend tried

## Next slice

**The per-part typed channel, minimum (gap 8)** - the gap this family blocks on: a writer
resolves its aspect's exact typed input from the touching Variable Store instead of only the
network's integer channel, starting with the Audio Writer's `sound` aspect so the briefed
assertion becomes expressible. It is `deep`-shaped (new network semantics), needs a design
ruling on per-part vs per-network values, and the in-game assertion is: the store at the
writer's cable holds `string:minecraft:block.note_block.bell`, the writer's `sound` aspect is
selected, `/integrateddynamics info` on the writer reads
`audio_written east=sound:minecraft:block.note_block.bell`, the Audio Reader on a facing cable
reads the bell play, and `SELFTEST=BG` demanding `minecraft:block.note_block.harp` fails
naming the observed bell id. Gate first: the channel's design ruling (the pin's
`LevelWriteHost::play_sound` is already proven in slice 49).

## Slice 54: the Audio Writer's string `sound` aspect - fourth independent re-gate at `7ec3f5b` (blocked)

**Chosen from** the port's own `## Next slice` and the brief
`var/migration/brief-slice-integrateddynamics-topup.md`, re-dispatched as a top-up re-gate
pass (slices 50, 51, 52 and 53 recorded the same gate on 2026-12-21 and 2026-12-22). This pass
re-runs every pin-gated surface check independently rather than reusing a verdict; fresh
evidence: `ports/_shared/evidence/integrateddynamics-audiowriter-sound/regate4-7ec3f5b.log`
(earlier: `gate.log`, `regate-7ec3f5b.log`, `regate2-7ec3f5b.log`, `regate3-7ec3f5b.log`).

**Gate state 2026-12-22:** `licence-gate.py` exit 0 (MIT, dispatchable),
`dispatch-gate.py` exit 0 (ours on main -> an Update), `precheck-mod.py` exit 3 (its
"already ported - not a new dispatch ... continue it, do not scaffold anew" verdict);
registry `main` head is **0.2.46** (the newest `[[versions]]` record of
`mods/integrateddynamics.toml`, kind `native-mod`, name "Integrated Dynamics") and **no open PR**
carries this id (`gh pr list -R horizon-rust/horizon-mods --state open --search integrateddynamics`
-> none). Delivered package 0.2.46, 273,030 B sha256 `50a2d412…` (manifest and Cargo.toml both
0.2.46), identical to the newest record on `main`. No version is taken: the gate is blocked and
no product bytes change; the next product change is 0.2.47. Owner check: 51 active sessions,
and the only active one titled `integrateddynamics topup slice` is this one
(`ses_d62d66b84ffej1YnKSkp9KnReC`).

**The gate re-verified: a touching Variable Store's string cannot reach a writer
(`blocked(per-part-typed-channel)`).** Three measurements, fresh in the re-gate log:

- **The port's writers take the integer channel only**: `apply_effect_writer`,
  `apply_inventory_writer`, `apply_machine_writer`, `apply_entity_writer` and
  `apply_audio_writer` are all called with `value` = `channel_value(&readings)`
  (`support.rs:3323`, `:3351`, `:3357`, `:3363`, `:3369`, `:3374`) - a `u8`
  (`channel_value`, `runtime.rs:2987`); `apply_audio_writer`'s parameter is `channel: u8`
  (`support.rs:1075-1081`).
- **A string has no redstone level**: `TypedValue::redstone_level()` maps `String` (with
  `Double` and `List`) to 0 (`runtime.rs:2835`), so the store's
  `string:minecraft:block.note_block.bell` contributes 0 to the channel. The exact typed value
  is read only by `info`, `transform` and the card click (`typed_at` at `support.rs:2995`,
  `:3241`, `:3338`, `:3720`, `:4891`); the one `carried` typed value flows reader -> touching
  store (`set_typed_value` at `:3340`), never into a writer.
- **The pin has no typed-value channel**: at `7ec3f5b` the SDK source has 13 hits for
  `typed_value|TypedValue|typed value` (all unrelated: game rules, data maps, installation
  tokens, permission queries, one SNBT test name), 4 for `aspect` (all a test JSON ingredient
  type name `mymod:aspect`), 68 for `variable` (every hit an `unused_variables` lint line or the
  "Environment variable" doc) and 250 for `channel` (RGB colour/tint channels, `mpsc`, packet/
  plugin payload channels, animation channels, announced chat channels, release-channel docs) -
  and 0 for `struct|enum|trait Variable`, `VariableStore` and `AspectRegistry`: no mod-facing
  typed-value channel, aspect value type or variable-system type. `play_sound` itself is present
  (`horizon-mod-vocab/src/world/types.rs:1824-1833`) and already proven by slice 49.

The recorded in-game differential still shows it: e2e phase AI holds `string:hello` in a store
and asserts the cable channel and the writer's probe read 0 with the lamp dark
(`tools/e2e.sh:131-136`, `:3188-3196`), in a recorded green hosted run. The Audio Writer's
aspect is an instrument index (`AudioAspect`, 27 instrument names, `runtime.rs:1106`, `:1141`),
so there is no `sound` aspect to select and the briefed `audio_written east=sound:…` assertion
cannot be expressed. The jar carries the family
(`models/aspect/write/string/audio/{sound,text}.json`, their textures, and the lang keys
`aspect.integrateddynamics.write.string.audio.sound` "Sound" / "Play the given sound name" and
`...audio.text` "Text" / "Convert the given text to speech"); its `part_audio_writer` recipe
needs `variable_transformer_output` (gap 1). The per-part typed channel is gap 8: a deep,
design-ruled slice of its own (the next-slice proposal below), not something this re-gate
invents.

### Coverage (slice 54, re-gate)

| family in the jar | state | where |
|---|---|---|
| `aspect.integrateddynamics.write.string.audio.sound` (STRING_SOUND) | **blocked(per-part-typed-channel)** | the store's string reaches the network as redstone level 0 only; no typed channel to a writer; no `sound` aspect in `AudioAspect` |
| `aspect.integrateddynamics.write.string.audio.text` | **blocked(per-part-typed-channel)** | same gate (and upstream's text-to-speech has no pin surface) |
| the integer note aspects (one per instrument) | **tested** | slice 49 (run 50711039869) |
| `part_audio_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |

### Harness check

`tools/e2e.sh` already supports the offscreen capture the screenshot ruling requires:
`SHOT_DIR` (l.497-498), the `--offscreen` launch (l.546-550) and 12 `ctl screenshot`
calls, one per in-game phase. No harness edit is needed: this slice has no in-game leg to
capture.

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the Audio Writer's string sound aspect is blocked(per-part-typed-channel) at the pin, so the re-gate evidence is the deliverable and no frame could show an aspect the port cannot select), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, blocked gate, no product bytes changed); single backend: no other backend tried

## Next slice

**The per-part typed channel, minimum (gap 8)** - the gap this family blocks on: a writer
resolves its aspect's exact typed input from the touching Variable Store instead of only the
network's integer channel, starting with the Audio Writer's `sound` aspect so the briefed
assertion becomes expressible. It is `deep`-shaped (new network semantics), needs a design
ruling on per-part vs per-network values, and the in-game assertion is: the store at the
writer's cable holds `string:minecraft:block.note_block.bell`, the writer's `sound` aspect is
selected, `/integrateddynamics info` on the writer reads
`audio_written east=sound:minecraft:block.note_block.bell`, the Audio Reader on a facing cable
reads the bell play, and `SELFTEST=BG` demanding `minecraft:block.note_block.harp` fails
naming the observed bell id. Gate first: the channel's design ruling (the pin's
`LevelWriteHost::play_sound` is already proven in slice 49).

## Slice 55: the Audio Writer's string `sound` aspect - fifth independent re-gate at `7ec3f5b` (blocked)

**Chosen from** the port's own `## Next slice` and the brief
`var/migration/brief-slice-integrateddynamics-topup.md`, re-dispatched as a top-up re-gate
pass (slices 50, 51, 52, 53 and 54 recorded the same gate on 2026-12-21 and 2026-12-22). This pass
re-runs every pin-gated surface check independently rather than reusing a verdict; fresh
evidence: `ports/_shared/evidence/integrateddynamics-audiowriter-sound/regate5-7ec3f5b.log`
(earlier: `gate.log`, `regate-7ec3f5b.log`, `regate2-7ec3f5b.log`, `regate3-7ec3f5b.log`,
`regate4-7ec3f5b.log`).

**Gate state 2026-12-22:** `licence-gate.py` exit 0 (MIT, dispatchable),
`dispatch-gate.py` exit 0 (ours on main -> an Update), `precheck-mod.py` exit 3 (its
"already ported - not a new dispatch ... continue it, do not scaffold anew" verdict);
registry `main` head is **0.2.46** (`mods/integrateddynamics.toml`, kind `native-mod`, name
"Integrated Dynamics", newest `[[versions]]` 0.2.46 published 2026-12-21) and **no open PR**
carries this id (`gh pr list -R horizon-rust/horizon-mods --state open --search integrateddynamics`
-> no rows). Delivered package 0.2.46, 273,030 B sha256 `50a2d412…` (manifest and Cargo.toml both
0.2.46), identical to the newest record on `main`. No version is taken: the gate is blocked and
no product bytes change; the next product change is 0.2.47. Owner check: 55 active sessions,
and the only active one titled `integrateddynamics topup slice` is this one
(`ses_d62d17ce1ffeEAGOnRuNi9gnjN`).

**The gate re-verified: a touching Variable Store's string cannot reach a writer
(`blocked(per-part-typed-channel)`).** Three measurements, fresh in the re-gate log:

- **The port's writers take the integer channel only**: `let value = channel_value(&readings)`
  (`support.rs:3323`) feeds `apply_effect_writer`, `apply_inventory_writer`,
  `apply_machine_writer`, `apply_entity_writer` and `apply_audio_writer` (`support.rs:3351`,
  `:3357`, `:3363`, `:3369`, `:3374`) - a `u8` (`channel_value`, `runtime.rs:2987`);
  `apply_audio_writer`'s parameter is `channel: u8` (`support.rs:1075-1081`).
- **A string has no redstone level**: `TypedValue::redstone_level()` maps `String` (with
  `Double` and `List`) to 0 (`runtime.rs:2830-2839`), so the store's
  `string:minecraft:block.note_block.bell` contributes 0 to the channel. The exact typed value
  is read only by `info`, `transform` and the card click (`typed_at` at `support.rs:302`
  definition, `:2995`, `:3241`, `:3338`, `:3720`, `:4891`); the one `carried` typed value flows
  reader -> touching store (`set_typed_value` at `:3340`), never into a writer.
- **The pin has no typed-value channel**: at `7ec3f5b` the SDK source has 13 hits for
  `typed_value|TypedValue|typed value` (all unrelated: game-rule/data-map docs, installation
  tokens, a permission query, `inside_write` docs and two test names), 4 for `aspect` (all a
  test JSON ingredient type name `mymod:aspect`), 68 for `variable` (67 `unused_variables`
  lint lines and one "Environment variable" doc) and 213 for `channel` case-sensitive (250
  with `-i`; RGB colour/tint channels, `mpsc` channel pools, packet/plugin/raw payload
  channels, animation channels, announced chat channels, payload channels) - and 0 for
  `struct|enum|trait Variable`, `VariableStore`, `AspectRegistry` and `Aspect`: no mod-facing
  typed-value channel, aspect value type or variable-system type. `play_sound` itself is
  present (`horizon-mod-vocab/src/world/types.rs:1825`) and already proven by slice 49.

The recorded in-game differential still shows it: e2e phase AI holds `string:hello` in a store
and asserts the cable channel and the writer's probe read 0 with the lamp dark
(`tools/e2e.sh:131-136`, `:3188-3196`), in a recorded green hosted run. The Audio Writer's
aspect is an instrument index (`AudioAspect`, 27 instrument names, `runtime.rs:1106`, `:1141`),
so there is no `sound` aspect to select and the briefed `audio_written east=sound:…` assertion
cannot be expressed. The jar carries the family
(`models/aspect/write/string/audio/{sound,text}.json`, their textures, and the lang keys
`aspect.integrateddynamics.write.string.audio.sound` "Sound" / "Play the given sound name" and
`...audio.text` "Text" / "Convert the given text to speech"); its `part_audio_writer` recipe
needs `variable_transformer_output` (gap 1). The per-part typed channel is gap 8: a deep,
design-ruled slice of its own (the next-slice proposal below), not something this re-gate
invents.

### Coverage (slice 55, re-gate)

| family in the jar | state | where |
|---|---|---|
| `aspect.integrateddynamics.write.string.audio.sound` (STRING_SOUND) | **blocked(per-part-typed-channel)** | the store's string reaches the network as redstone level 0 only; no typed channel to a writer; no `sound` aspect in `AudioAspect` |
| `aspect.integrateddynamics.write.string.audio.text` | **blocked(per-part-typed-channel)** | same gate (and upstream's text-to-speech has no pin surface) |
| the integer note aspects (one per instrument) | **tested** | slice 49 (run 50711039869) |
| `part_audio_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |

### Harness check

`tools/e2e.sh` already supports the offscreen capture the screenshot ruling requires:
`SHOT_DIR` (l.494-498), the `--offscreen` launch (l.546-550) and 12 `ctl screenshot`
calls, one per in-game phase. No harness edit is needed: this slice has no in-game leg to
capture.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the Audio Writer's string sound aspect is blocked(per-part-typed-channel) at the pin, so the re-gate evidence is the deliverable and no frame could show an aspect the port cannot select), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, blocked gate, no product bytes changed); single backend: no other backend tried

## Next slice

**The per-part typed channel, minimum (gap 8)** - the gap this family blocks on: a writer
resolves its aspect's exact typed input from the touching Variable Store instead of only the
network's integer channel, starting with the Audio Writer's `sound` aspect so the briefed
assertion becomes expressible. It is `deep`-shaped (new network semantics), needs a design
ruling on per-part vs per-network values, and the in-game assertion is: the store at the
writer's cable holds `string:minecraft:block.note_block.bell`, the writer's `sound` aspect is
selected, `/integrateddynamics info` on the writer reads
`audio_written east=sound:minecraft:block.note_block.bell`, the Audio Reader on a facing cable
reads the bell play, and `SELFTEST=BG` demanding `minecraft:block.note_block.harp` fails
naming the observed bell id. Gate first: the channel's design ruling (the pin's
`LevelWriteHost::play_sound` is already proven in slice 49).

## Slice 56: the Audio Writer's string `sound` aspect - sixth independent re-gate at `7ec3f5b` (blocked)

**Chosen from** the port's own `## Next slice` and the brief
`var/migration/brief-slice-integrateddynamics-topup.md`, re-dispatched as a top-up re-gate
pass (slices 50-55 recorded the same gate on 2026-12-21 and 2026-12-22). This pass re-runs
every pin-gated surface check independently rather than reusing a verdict; fresh evidence:
`ports/_shared/evidence/integrateddynamics-audiowriter-sound/regate6-7ec3f5b.log`
(earlier: `gate.log`, `regate-7ec3f5b.log`, `regate2-7ec3f5b.log`, `regate3-7ec3f5b.log`,
`regate4-7ec3f5b.log`, `regate5-7ec3f5b.log`).

**Gate state 2026-12-22:** `licence-gate.py` exit 0 (MIT, dispatchable),
`dispatch-gate.py` exit 0 (ours on main -> an Update), `precheck-mod.py` exit 3 (its
"already ported - not a new dispatch ... continue it, do not scaffold anew" verdict);
registry `main` head is **0.2.46** (`mods/integrateddynamics.toml`, kind `native-mod`, name
"Integrated Dynamics", newest `[[versions]]` 0.2.46 published 2026-12-21, 38 versions) and
**no open PR** carries this id (`gh pr list -R horizon-rust/horizon-mods --state open
--search integrateddynamics` -> no rows). Delivered package 0.2.46, 273,030 B sha256
`50a2d412…` (manifest and Cargo.toml both 0.2.46), identical to the newest record on `main`.
No version is taken: the gate is blocked and no product bytes change; the next product
change is 0.2.47. Owner check: 54 active sessions, and the only active one titled
`integrateddynamics topup slice` is this one (`ses_d62c95785ffeDB731olVUbdZox`).

**The gate re-verified: a touching Variable Store's string cannot reach a writer
(`blocked(per-part-typed-channel)`).** Three measurements, fresh in the re-gate log:

- **The port's writers take the integer channel only**: `let value = channel_value(&readings)`
  (`support.rs:3323`) feeds `apply_effect_writer`, `apply_inventory_writer`,
  `apply_machine_writer`, `apply_entity_writer` and `apply_audio_writer` (`support.rs:3351`,
  `:3357`, `:3363`, `:3369`, `:3374`; the definitions are at `:903`, `:932`, `:1008`, `:1037`,
  `:1075`) - a `u8` (`channel_value`, `runtime.rs:2987`);
  `apply_audio_writer`'s parameter is `channel: u8` (`support.rs:1075-1081`).
- **A string has no redstone level**: `TypedValue::redstone_level()` maps `String` (with
  `Double` and `List`) to 0 (`runtime.rs:2830-2839`), so the store's
  `string:minecraft:block.note_block.bell` contributes 0 to the channel. The exact typed value
  is read only by `info`, `transform` and the card click (`typed_at` at `support.rs:302`
  definition, `:2995`, `:3241`, `:3338`, `:3720`, `:4891`); the one `carried` typed value flows
  reader -> touching store (`set_typed_value` at `:359`, called at `:3340`), never into a writer.
- **The pin has no typed-value channel**: at `7ec3f5b` the SDK source has 13 hits for
  `typed_value|TypedValue|typed value` (all unrelated: game-rule/data-map docs, installation
  tokens, a permission query, `inside_write` docs and two test names), 4 for `aspect` (all a
  test JSON ingredient type name `mymod:aspect`), 68 for `variable` (67 `unused_variables`
  lint lines and one "Environment variable" doc) and 213 for `channel` case-sensitive (250
  with `-i`; RGB colour/tint channels, `mpsc` channel pools, packet/plugin/raw payload
  channels, animation channels, announced chat channels) - and 0 for `struct|enum|trait
  Variable`, `VariableStore`, `AspectRegistry` and `Aspect`: no mod-facing typed-value channel,
  aspect value type or variable-system type. `play_sound` itself is present
  (`horizon-mod-vocab/src/world/types.rs:1825`) and already proven by slice 49.

The recorded in-game differential still shows it: e2e phase AI holds `string:hello` in a store
and asserts the cable channel and the writer's probe read 0 with the lamp dark
(`tools/e2e.sh:131-136`, `:3188-3196`), in a recorded green hosted run
(`ports/_shared/evidence/integrateddynamics/e2e-slice37-default.log`, `EXIT:0`, whose PASS
line says "a string typed value held string:hello exact with the cable channel and writer
probe at 0"). The Audio Writer's aspect is an instrument index (`AUDIO_INSTRUMENTS` `[&str;
27]`, `runtime.rs:1106`; `AudioAspect(u8)`, `:1141`), so there is no `sound` aspect to select
and the briefed `audio_written east=sound:…` assertion cannot be expressed. The jar carries
the family (`models/aspect/write/string/audio/{sound,text}.json` 120/119 B, their textures
144/328 B, and the lang keys `aspect.integrateddynamics.write.string.audio.sound` "Sound" /
"Play the given sound name" and `...audio.text` "Text" / "Convert the given text to speech");
its `part_audio_writer` recipe needs `variable_transformer_output` (gap 1). The per-part typed
channel is gap 8: a deep, design-ruled slice of its own (the next-slice proposal below), not
something this re-gate invents.

### Coverage (slice 56, re-gate)

| family in the jar | state | where |
|---|---|---|
| `aspect.integrateddynamics.write.string.audio.sound` (STRING_SOUND) | **blocked(per-part-typed-channel)** | the store's string reaches the network as redstone level 0 only; no typed channel to a writer; no `sound` aspect in `AudioAspect` |
| `aspect.integrateddynamics.write.string.audio.text` | **blocked(per-part-typed-channel)** | same gate (and upstream's text-to-speech has no pin surface) |
| the integer note aspects (one per instrument) | **tested** | slice 49 (run 50711039869) |
| `part_audio_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |

### Harness check

`tools/e2e.sh` already supports the offscreen capture the screenshot ruling requires:
`SHOT_DIR` (l.497-498), the `--offscreen` launch (l.546-550) and 12 `ctl screenshot`
calls, one per in-game phase (l.3462, 3521, 3584, 3645, 3708, 3771, 3835, 3897, 3987, 4057,
4422, 4491). No harness edit is needed: this slice has no in-game leg to capture.

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the Audio Writer's string sound aspect is blocked(per-part-typed-channel) at the pin, so the re-gate evidence is the deliverable and no frame could show an aspect the port cannot select), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, blocked gate, no product bytes changed); single backend: no other backend tried

## Next slice

**The per-part typed channel, minimum (gap 8)** - the gap this family blocks on: a writer
resolves its aspect's exact typed input from the touching Variable Store instead of only the
network's integer channel, starting with the Audio Writer's `sound` aspect so the briefed
assertion becomes expressible. It is `deep`-shaped (new network semantics), needs a design
ruling on per-part vs per-network values, and the in-game assertion is: the store at the
writer's cable holds `string:minecraft:block.note_block.bell`, the writer's `sound` aspect is
selected, `/integrateddynamics info` on the writer reads
`audio_written east=sound:minecraft:block.note_block.bell`, the Audio Reader on a facing cable
reads the bell play, and `SELFTEST=BG` demanding `minecraft:block.note_block.harp` fails
naming the observed bell id. Gate first: the channel's design ruling (the pin's
`LevelWriteHost::play_sound` is already proven in slice 49).

## Slice 57: the Audio Writer's string `sound` aspect - seventh independent re-gate at `7ec3f5b` (blocked)

**Chosen from** the port's own `## Next slice` and the brief
`var/migration/brief-slice-integrateddynamics-topup.md`, re-dispatched as a top-up re-gate
pass (slices 50-56 recorded the same gate on 2026-12-21 and 2026-12-22). This pass re-runs
every pin-gated surface check independently rather than reusing a verdict; fresh evidence:
`ports/_shared/evidence/integrateddynamics-audiowriter-sound/regate7-7ec3f5b.log`
(earlier: `gate.log`, `regate-7ec3f5b.log`, `regate2-7ec3f5b.log`, `regate3-7ec3f5b.log`,
`regate4-7ec3f5b.log`, `regate5-7ec3f5b.log`, `regate6-7ec3f5b.log`).

**Gate state 2026-12-22:** `licence-gate.py` exit 0 (MIT, dispatchable),
`dispatch-gate.py` exit 0 (ours on main -> an Update), `precheck-mod.py` exit 3 (its
"already ported - not a new dispatch ... continue it, do not scaffold anew" verdict);
registry `main` head is **0.2.46** (`mods/integrateddynamics.toml`, kind `native-mod`, name
"Integrated Dynamics", newest `[[versions]]` 0.2.46 published 2026-12-21, 38 versions) and
**no open PR** carries this id (`gh pr list -R horizon-rust/horizon-mods --state open
--search integrateddynamics` -> no rows). Delivered package 0.2.46, 273,030 B sha256
`50a2d412…` (manifest and Cargo.toml both 0.2.46), identical to the newest record on `main`.
No version is taken: the gate is blocked and no product bytes change; the next product
change is 0.2.47. Owner check: 59 active sessions, and the only active one titled
`integrateddynamics topup slice` is this one (`ses_d62badb4bffejFPanIrbYkruuB`).

**The gate re-verified: a touching Variable Store's string cannot reach a writer
(`blocked(per-part-typed-channel)`).** Three measurements, fresh in the re-gate log:

- **The port's writers take the integer channel only**: `let value = channel_value(&readings)`
  (`support.rs:3323`) feeds `apply_effect_writer`, `apply_inventory_writer`,
  `apply_machine_writer`, `apply_entity_writer` and `apply_audio_writer` (`support.rs:3351`,
  `:3357`, `:3363`, `:3369`, `:3374`; the definitions are at `:903`, `:932`, `:1008`, `:1037`,
  `:1075`) - a `u8` (`channel_value`, `runtime.rs:2987`);
  `apply_audio_writer`'s parameter is `channel: u8` (`support.rs:1075-1081`).
- **A string has no redstone level**: `TypedValue::redstone_level()` maps `String` (with
  `Double` and `List`) to 0 (`runtime.rs:2830-2839`), so the store's
  `string:minecraft:block.note_block.bell` contributes 0 to the channel. The exact typed value
  is read only by `info`, `transform` and the card click (`typed_at` at `support.rs:302`
  definition, `:2995`, `:3241`, `:3338`, `:3720`, `:4891`); the one `carried` typed value flows
  reader -> touching store (`set_typed_value` at `:359`, called at `:3340`), never into a writer.
- **The pin has no typed-value channel**: at `7ec3f5b` the SDK source has 13 hits for
  `typed_value|TypedValue|typed value` (all unrelated: game-rule/data-map docs, installation
  tokens, a permission query, `inside_write` docs and two test names), 4 for `aspect` (all a
  test JSON ingredient type name `mymod:aspect`), 68 for `variable` (67 `unused_variables`
  lint lines and one "Environment variable" doc) and 213 for `channel` case-sensitive (250
  with `-i`; RGB colour/tint channels, `mpsc` channel pools, packet/plugin/raw payload
  channels, animation channels, announced chat channels) - and 0 for `struct|enum|trait
  Variable`, `VariableStore`, `AspectRegistry` and `Aspect`: no mod-facing typed-value channel,
  aspect value type or variable-system type. `play_sound` itself is present
  (`horizon-mod-vocab/src/world/types.rs:1825`) and already proven by slice 49.

The recorded in-game differential still shows it: e2e phase AI holds `string:hello` in a store
and asserts the cable channel and the writer's probe read 0 with the lamp dark
(`tools/e2e.sh:131-136`, `:3188-3196`), in a recorded green hosted run
(`ports/_shared/evidence/integrateddynamics/e2e-slice37-default.log`, `EXIT:0`, whose PASS
line says "a string typed value held string:hello exact with the cable channel and writer
probe at 0"). The Audio Writer's aspect is an instrument index (`AUDIO_INSTRUMENTS` `[&str;
27]`, `runtime.rs:1106`; `AudioAspect(u8)`, `:1141`), so there is no `sound` aspect to select
and the briefed `audio_written east=sound:…` assertion cannot be expressed. The jar carries
the family (`models/aspect/write/string/audio/{sound,text}.json` 120/119 B, their textures
144/328 B, and the lang keys `aspect.integrateddynamics.write.string.audio.sound` "Sound" /
"Play the given sound name" and `...audio.text` "Text" / "Convert the given text to speech");
its `part_audio_writer` recipe needs `variable_transformer_output` (gap 1). The per-part typed
channel is gap 8: a deep, design-ruled slice of its own (the next-slice proposal below), not
something this re-gate invents.

### Coverage (slice 57, re-gate)

| family in the jar | state | where |
|---|---|---|
| `aspect.integrateddynamics.write.string.audio.sound` (STRING_SOUND) | **blocked(per-part-typed-channel)** | the store's string reaches the network as redstone level 0 only; no typed channel to a writer; no `sound` aspect in `AudioAspect` |
| `aspect.integrateddynamics.write.string.audio.text` | **blocked(per-part-typed-channel)** | same gate (and upstream's text-to-speech has no pin surface) |
| the integer note aspects (one per instrument) | **tested** | slice 49 (run 50711039869) |
| `part_audio_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |

### Harness check

`tools/e2e.sh` already supports the offscreen capture the screenshot ruling requires:
`SHOT_DIR` (l.497-498), the `--offscreen` launch (l.546-550) and 12 `ctl screenshot`
calls, one per in-game phase (l.3462, 3521, 3584, 3645, 3708, 3771, 3835, 3897, 3987, 4057,
4422, 4491). No harness edit is needed: this slice has no in-game leg to capture.

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the Audio Writer's string sound aspect is blocked(per-part-typed-channel) at the pin, so the re-gate evidence is the deliverable and no frame could show an aspect the port cannot select), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, blocked gate, no product bytes changed); single backend: no other backend tried

## Next slice

**The per-part typed channel, minimum (gap 8)** - the gap this family blocks on: a writer
resolves its aspect's exact typed input from the touching Variable Store instead of only the
network's integer channel, starting with the Audio Writer's `sound` aspect so the briefed
assertion becomes expressible. It is `deep`-shaped (new network semantics), needs a design
ruling on per-part vs per-network values, and the in-game assertion is: the store at the
writer's cable holds `string:minecraft:block.note_block.bell`, the writer's `sound` aspect is
selected, `/integrateddynamics info` on the writer reads
`audio_written east=sound:minecraft:block.note_block.bell`, the Audio Reader on a facing cable
reads the bell play, and `SELFTEST=BG` demanding `minecraft:block.note_block.harp` fails
naming the observed bell id. Gate first: the channel's design ruling (the pin's
`LevelWriteHost::play_sound` is already proven in slice 49).

## Slice 58: the Audio Writer's string `sound` aspect - eighth independent re-gate at `7ec3f5b` (blocked)

**Chosen from** the port's own `## Next slice` and the brief
`var/migration/brief-slice-integrateddynamics-topup.md`, re-dispatched as a top-up re-gate
pass (slices 50-57 recorded the same gate on 2026-12-21 and 2026-12-22). This pass re-runs
every pin-gated surface check independently rather than reusing a verdict; fresh evidence:
`ports/_shared/evidence/integrateddynamics-audiowriter-sound/regate8-7ec3f5b.log`
(earlier: `gate.log`, `regate-7ec3f5b.log`, `regate2-7ec3f5b.log`, `regate3-7ec3f5b.log`,
`regate4-7ec3f5b.log`, `regate5-7ec3f5b.log`, `regate6-7ec3f5b.log`, `regate7-7ec3f5b.log`).

**Gate state 2026-12-22:** `licence-gate.py` exit 0 (MIT, dispatchable),
`dispatch-gate.py` exit 0 (ours on main -> an Update), `precheck-mod.py` exit 3 (its
"already ported - not a new dispatch ... continue it, do not scaffold anew" verdict);
registry `main` head is **0.2.46** (`mods/integrateddynamics.toml`, kind `native-mod`, name
"Integrated Dynamics", newest `[[versions]]` 0.2.46 published 2026-12-21, 38 versions) and
**no open PR** carries this id (`gh pr list -R horizon-rust/horizon-mods --state open
--search integrateddynamics` -> no rows). Delivered package 0.2.46, 273,030 B sha256
`50a2d412…` (manifest and Cargo.toml both 0.2.46), identical to the newest record on `main`.
No version is taken: the gate is blocked and no product bytes change; the next product
change is 0.2.47. Owner check: 55 active sessions, and the only active one titled
`integrateddynamics topup slice` is this one (`ses_d62b105faffeWj7uTFthUZzNeG`).

**The gate re-verified: a touching Variable Store's string cannot reach a writer
(`blocked(per-part-typed-channel)`).** Three measurements, fresh in the re-gate log:

- **The port's writers take the integer channel only**: `let value = channel_value(&readings)`
  (`support.rs:3323`) feeds `apply_effect_writer`, `apply_inventory_writer`,
  `apply_machine_writer`, `apply_entity_writer` and `apply_audio_writer` (`support.rs:3351`,
  `:3357`, `:3363`, `:3369`, `:3374`; the definitions are at `:903`, `:932`, `:1008`, `:1037`,
  `:1075`) - a `u8` (`channel_value`, `runtime.rs:2987`);
  `apply_audio_writer`'s parameter is `channel: u8` (`support.rs:1075-1081`).
- **A string has no redstone level**: `TypedValue::redstone_level()` maps `String` (with
  `Double` and `List`) to 0 (`runtime.rs:2830-2839`), so the store's
  `string:minecraft:block.note_block.bell` contributes 0 to the channel. The exact typed value
  is read only by `info`, `transform` and the card click (`typed_at` at `support.rs:302`
  definition, `:2995`, `:3241`, `:3338`, `:3720`, `:4891`); the one `carried` typed value flows
  reader -> touching store (`set_typed_value` at `:359`, called at `:3340`), never into a writer.
- **The pin has no typed-value channel**: at `7ec3f5b` the SDK source has 13 hits for
  `typed_value|TypedValue|typed value` (all unrelated: game-rule/data-map docs, installation
  tokens, a permission query, `inside_write` docs and two test names), 4 for `aspect` (all a
  test JSON ingredient type name `mymod:aspect`), 68 for `variable` (67 `unused_variables`
  lint lines and one "Environment variable" doc) and 213 for `channel` case-sensitive (250
  with `-i`; RGB colour/tint channels, `mpsc` channel pools, packet/plugin/raw payload
  channels, animation channels, announced chat channels) - and 0 for `struct|enum|trait
  Variable`, `VariableStore`, `AspectRegistry` and `Aspect`: no mod-facing typed-value channel,
  aspect value type or variable-system type. `play_sound` itself is present
  (`horizon-mod-vocab/src/world/types.rs:1825`) and already proven by slice 49.

The recorded in-game differential still shows it: e2e phase AI holds `string:hello` in a store
and asserts the cable channel and the writer's probe read 0 with the lamp dark
(`tools/e2e.sh:131-136`, `:3188-3196`), in a recorded green hosted run
(`ports/_shared/evidence/integrateddynamics/e2e-slice37-default.log`, `EXIT:0`, whose PASS
line says "a string typed value held string:hello exact with the cable channel and writer
probe at 0"). The Audio Writer's aspect is an instrument index (`AUDIO_INSTRUMENTS` `[&str;
27]`, `runtime.rs:1106`; `AudioAspect(u8)`, `:1141`), so there is no `sound` aspect to select
and the briefed `audio_written east=sound:…` assertion cannot be expressed. The jar carries
the family (`models/aspect/write/string/audio/{sound,text}.json` 120/119 B, their textures
144/328 B, and the lang keys `aspect.integrateddynamics.write.string.audio.sound` "Sound" /
"Play the given sound name" and `...audio.text` "Text" / "Convert the given text to speech");
its `part_audio_writer` recipe needs `variable_transformer_output` (gap 1). The per-part typed
channel is gap 8: a deep, design-ruled slice of its own (the next-slice proposal below), not
something this re-gate invents.

### Coverage (slice 58, re-gate)

| family in the jar | state | where |
|---|---|---|
| `aspect.integrateddynamics.write.string.audio.sound` (STRING_SOUND) | **blocked(per-part-typed-channel)** | the store's string reaches the network as redstone level 0 only; no typed channel to a writer; no `sound` aspect in `AudioAspect` |
| `aspect.integrateddynamics.write.string.audio.text` | **blocked(per-part-typed-channel)** | same gate (and upstream's text-to-speech has no pin surface) |
| the integer note aspects (one per instrument) | **tested** | slice 49 (run 50711039869) |
| `part_audio_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |

### Harness check

`tools/e2e.sh` already supports the offscreen capture the screenshot ruling requires:
`SHOT_DIR` (l.497-498), the `--offscreen` launch (l.546-550) and 12 `ctl screenshot`
calls, one per in-game phase (l.3462, 3521, 3584, 3645, 3708, 3771, 3835, 3897, 3987, 4057,
4422, 4491). No harness edit is needed: this slice has no in-game leg to capture.

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the Audio Writer's string sound aspect is blocked(per-part-typed-channel) at the pin, so the re-gate evidence is the deliverable and no frame could show an aspect the port cannot select), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, blocked gate, no product bytes changed); single backend: no other backend tried

## Next slice

**The per-part typed channel, minimum (gap 8)** - the gap this family blocks on: a writer
resolves its aspect's exact typed input from the touching Variable Store instead of only the
network's integer channel, starting with the Audio Writer's `sound` aspect so the briefed
assertion becomes expressible. It is `deep`-shaped (new network semantics), needs a design
ruling on per-part vs per-network values, and the in-game assertion is: the store at the
writer's cable holds `string:minecraft:block.note_block.bell`, the writer's `sound` aspect is
selected, `/integrateddynamics info` on the writer reads
`audio_written east=sound:minecraft:block.note_block.bell`, the Audio Reader on a facing cable
reads the bell play, and `SELFTEST=BG` demanding `minecraft:block.note_block.harp` fails
naming the observed bell id. Gate first: the channel's design ruling (the pin's
`LevelWriteHost::play_sound` is already proven in slice 49).

## Slice 59: the Audio Writer's string `sound` aspect — per-part typed channel minimum (gap 8) at `ee172b7`

**Chosen from** the port's own `## Next slice` and the brief
`var/migration/brief-slice-integrateddynamics-next.md`, gate-first. Campaign pin re-cut first
per the pin gate: `ports/tools/repin-port.sh integrateddynamics --bump patch --apply` moved
the manifest `0.2.47 -> 0.2.48`, game `26.3 -> 26.4.1`, Horizon `c666da0…` ->
`ee172b7b26ebc080a62d0914363e5e3c4de68c84` (mixins `4b21053b…` unchanged), and staged
`.horizon/sdk/`; `repin-port.sh integrateddynamics --check` `EXIT:0`. Dispatch gates:
`licence-gate.py` exit 0 (MIT rank 0, dispatchable), `dispatch-gate.py` exit 0 (OURS on main
-> an Update), `precheck-mod.py` exit 3 ("already ported - continue it, do not scaffold
anew"). Registry `main` newest `[[versions]]` record is **0.2.46** (kind `native-mod`, owner
AdLf0208), and no open PR carries the id; 0.2.48 is free. Gate log:
`ports/_shared/evidence/integrateddynamics-typedchannel/gate.log`.

### What the slice does

- **The minimum per-part typed channel (gap 8):** an Audio Writer's aspect is now
  `AudioWriterAspect` — either an instrument (`AudioAspect`, the slice-49 note aspects) or the
  string `sound` aspect. `AudioWriterAspect::from_name` accepts `sound` plus every instrument
  name; the Audio Reader still accepts only instruments and refuses `sound`.
- **Runtime (`src/runtime.rs`):** `audio_sound_from_input(&TypedValue)` returns only a
  non-empty string (other types/empty -> `None`); `audio_written_sound(sound, pos)` maps
  `minecraft:block.note_block.<instrument>` and
  `minecraft:block.note_block.imitate.<mob>` (`ender_dragon` -> `dragon`) to the instrument at
  `AUDIO_SOUND_NOTE = 12`, and returns `None` for any other sound id/NBT.
- **Glue (`src/support.rs`):** the saved writer aspect is `audio_writer_aspect` (default
  `harp`); `apply_audio_writer` dispatches on it. For `Sound`, it reads the first touching
  Variable Store's string via `touching_store_string`, plays that exact sound id through
  `LevelWriteHost::play_sound` (Records source, volume 3.0, pitch 1.0), records
  `WrittenAudio::Sound` and the resulting `NotePlay`, and skips when the store is absent/empty.
  `audio_written_line` prints `east=sound:<sound_id>` for the sound aspect (or
  `east=<instrument>:<note>` for an instrument, `-1` before writing). `/integrateddynamics
  aspect` accepts `sound` for an Audio Writer.
- **Harness (`tools/e2e.sh`):** repointed to the `ee172b7` pair / 26.4.1; added the `BG` phase
  (bell Audio Reader, `sound` aspect writer, store string bell -> channel 0 ->
  `audio_written east=sound:minecraft:block.note_block.bell`, reader `audio west=bell:12`,
  live harp rewrite -> `east=sound:minecraft:block.note_block.harp`), `SELFTEST=BG` flips the
  expected sound to harp, and the same default leg captures `audio-writer-sound.png`.

### Red -> green (TDD)

1. **Red** hosted run **51610234525** (`test/github-actions-integrateddynamics` @ `3c4013e`,
   GitHub-hosted `ubuntu-24.04`): `fmt.log` `EXIT:0`; `unit.log` `EXIT:101` with 15 compile
   errors for the new tests - 7 × `E0433` `AudioWriterAspect` not found, 8 × `E0425`
   `audio_sound_from_input` / `audio_written_sound` not found; e2e skipped by `needs: ladder`
   (`SHOT_GATE=SKIP`). Mirrored at
   `ports/_shared/evidence/github-actions-probes/integrateddynamics/run-51610234525/`.
2. **Green** hosted run **51612271059** (`-f selftest_name=BG`, branch SHA
   `31181a40cccc44eb56db19f259bdb2fa9ffea0c2`, `ROUTE_DECISION backend=github kind=full
   runner_label=ubuntu-24.04`): jobs `ladder=success e2e=success`; fmt `EXIT:0`; **135 tests
   passed, 0 failed**; clippy `EXIT:0` with 0 warnings; package built twice byte-identical
   **276,198 B** sha256 `f8b50be309cd1131d2ab9fd950042601c59b7d6b19b5cea4565da8233a39b022`
   (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; deployed to
   `ports/integrateddynamics/integrateddynamics.hmod` by `gh-slice.sh mirror`; default e2e
   **PASS** + `EXIT:0`; inverted `SELFTEST=BG` **FAIL** + `EXIT:1`; `SHOT_GATE=PASS`
   (13 frames). Mirrored at
   `ports/_shared/evidence/github-actions-probes/integrateddynamics/run-51612271059/` and
   copies under `ports/_shared/evidence/integrateddynamics/e2e-audiowritersound-{default,selftest}.log`.

### In-game proof (slice 59, BG phase)

Hosted default e2e transcript (`e2e-audiowritersound-default.log`, PASS + `EXIT:0`):

```
== BG: an Audio Writer's sound aspect plays the string its touching store holds ==
  Audio Reader at 199,101,2 (west): aspect bell
  Logic Cable at 199,101,2: value 0; status inactive
  Logic Cable at 199,101,2: audio west=bell:-1
  Audio Writer at 197,101,2 (east): aspect sound
  Logic Cable at 197,101,2: value 0; status inactive
  Logic Cable at 197,101,2: audio_written east=sound:minecraft:block.note_block.bell
  Logic Cable at 199,101,2: value 12; status active
  Logic Cable at 199,101,2: audio west=bell:12
  Logic Cable at 197,101,2: value 0; status inactive
  Logic Cable at 197,101,2: audio_written east=sound:minecraft:block.note_block.harp
```

The writer's cable channel stays 0 while the sound comes from the touching Variable Store's
string, proving the per-part typed path rather than the integer channel; the Audio Reader read
the bell play at 12, and the live rewrite to the harp string changed the readout. Hosted
inverted leg (`e2e-audiowritersound-selftest.log`) ended:

```
FAIL: BG (sound exact): the written sound is minecraft:block.note_block.bell, expected minecraft:block.note_block.harp (selftest: must fail)
EXIT:1
```

### Screenshots (run 51612271059)

13 frames captured in the default e2e leg (`SHOT_GATE=PASS`) and read-open against the parsed
assertions of their phases; the BG frame `audio-writer-sound.png` shows the sound-aspect Audio
Writer rig, the bell Audio Reader and the chat harp rewrite. Hashes/verdicts recorded as text
in `ports/_shared/evidence/integrateddynamics/slice59-shots-verdict.txt` (manifest:
`shots-51612271059/shots-manifest.txt`); all PNGs deleted locally, 0 residual PNGs.

### Coverage (slice 59)

| family in the jar | state | where |
|---|---|---|
| `aspect.integrateddynamics.write.string.audio.sound` (STRING_SOUND) | **tested** | BG: store string bell -> channel 0 inactive -> `audio_written east=sound:minecraft:block.note_block.bell`, reader `audio west=bell:12`, live harp rewrite; `SELFTEST=BG` fails + `EXIT:1` naming the bell; unit tests (`a_sound_aspect_reads_only_a_string_input`, `an_audio_writer_selects_the_sound_aspect`, `a_sound_play_records_its_instruments_note`, `a_sound_reads_back_as_the_bell_play`) |
| the integer note aspects (one per instrument) | **tested** | slice 49 (run 50711039869) and re-exercised in AW/AF/BF of this run (harp 7, bell/newest-wins) |
| `aspect.integrateddynamics.write.string.audio.text` (STRING_TEXT) | **blocked(text-to-speech:no-pin-surface)** | the pin's `LevelWriteHost` has `play_sound` only; no text-to-speech surface |
| `part_audio_writer` recipe | **not carried** | needs `variable_transformer_output` (gap 1) |
| the part screen | **not ported** | gap 3 |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 13 frame(s), sha256 1d190a5760f4e4b1a6ee4818959eaf324815e93c02ecde3ab69a68125dcf0693, 869583445bcf0e83ee47bce43a24e184f1ae2d9b5a929257b9aee5af9771fcf8, 143725c88e687613932b95d9c21db2c19c4fead679b6543f55032155bc3670a1, 1d33fe3632dfa63c3e7a1374a4978ed37766ca7b0f78dff68fb0d865eacada0d, 4850fba00434f5d30cdc5e838eb04e03ee5a9dfe875a104e3367c4beb6ca51e0, 3d4b2a5bca6cef796c09196ab38d2f56b60f4c88ee555ffb29baa11c42b93a6f, 636346c6905fff20659f5331014918c09be0b691b8b035581e850b07468c14b9, 7e63e6181355e21ab4de3669b34e0335413816840ea8ceba744c9b808c9fbfd2, 354607fe37c79592379e8e416b300d7c3646dc71a10d69dab0f839624fdb6f3c, fca5b0f9f02dfb6389e3838c03471ac4fccdd3f6f5bf5a705f84c4e08928ccea, 76b3c8d6825930e514aa3514b37cf15b0169cc3078be20cd62094aa6fe5618b7, b2d1b8c229fb54a89efa42064917998b32f560ec3fac48e8f4a56f705181f181, d26fef1541bd0ada364f7fbd8f963b279b9f4e944ae4c5a10beb1e65ad70e969, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

## Next slice

**The Extra-Dimensional Reader's `playercount` aspect** - from gap 2's remaining parts
(`part_extradimensional_reader` is still not carried; jar lang:
`parttype.integrateddynamics.extradimensional_reader` "Reads information that is shared for all
dimensions", aspect `aspect.integrateddynamics.read.integer.extradimensional.playercount`).
It fits the existing reader shape (`aspect_<face>`, operator `/integrateddynamics aspect`,
0..15 channel clamp beside the exact `info` readout) and the pin exposes the player list via
`host.players().server_players()`. In-game assertion: place a `part_extradimensional_reader`
on a cable face, select `/integrateddynamics aspect <pos> east playercount`, read
`/integrateddynamics info <pos>` as `value 1; status active` and the aspect as `playercount`
(one harness player) with the exact readout `playercount:1`; `SELFTEST=BH` demanding 0 must
fail naming the observed 1. Gate first: check the jar's `part_extradimensional_reader`
recipe/assets and whether the pin exposes the server player list at `ee172b7`
(`host.players().server_players()` exists); if the recipe's `variable_transformer_input`
remains gap 1, carry the part item and harness-give it as the other part slices do.

## Slice 60: the Extra-Dimensional Reader's `playercount` aspect

**Chosen from** the port's own `## Next slice` after slice 59, gate-first (logged in
`ports/_shared/evidence/integrateddynamics-extradimensionalreader/gate.log`):
`licence-gate.py` exit 0 (MIT, dispatchable), `dispatch-gate.py` exit 0 (ours on main -> an
Update), `precheck-mod.py` exit 3 ("already ported - continue it, do not scaffold anew").
Registry `main` head **0.2.48** (published 2026-12-24, sha256 `f8b50be309cd1131d2ab9fd950042601c59b7d6b19b5cea4565da8233a39b022`, game 26.4.1),
no open `integrateddynamics` PR; delivered package at gate 0.2.48, 276,198 B sha256
`f8b50be3…`; manifest already at `ee172b7` / 26.4.1 / mixins `4b21053b` (no recut needed).
Version **0.2.49** is this slice's product.

**Jar census** (jar `integrateddynamics-1.21.1-neoforge-1.38.2.jar`): `part_extradimensional_reader`
crafting recipe (`E / PVP / E`, `V = integrateddynamics:variable_transformer_input`,
`P = #c:ender_pearls`, `E = minecraft:ender_eye` — needs `variable_transformer_input`, gap 1, so
the recipe is **not carried**); blockstate (six facing variants), block model parent
`integrateddynamics:block/part_reader` with `extradimensional_reader_back/front` textures, item
model, and the lang keys `parttype.integrateddynamics.extradimensional_reader` /
`aspect.integrateddynamics.read.{integer.extradimensional.{playercount,ticktime,random},double.extradimensional.tps,list.extradimensional.players}`.

**SDK surface at `ee172b7`**: `Players::server_players` exists
(`ports/_shared/sdk/ee172b7/api-source/crates/horizon-mod-vocab/src/host/services.rs:498`),
reached via `ServicesServerHost` on `&dyn ServerHost` (not `&dyn Host` — the first compile
error was `E0599: no method named players found for &dyn Host`).

### What the slice does

- **The Extra-Dimensional Reader part** (`Part::ExtraDimensionalReader`, the
  `integrateddynamics:part_extradimensional_reader` item) is placed on a cable face by
  right-click or the operator `part` command, saved in the cable's block entity
  (`extradimensional_<face>` byte) like the other extra readers (the same state census: a
  seventh state value on six faces is over the pin's 65,536-state block limit).
- **Its aspect** is `playercount` (the default for a placed part; `/integrateddynamics aspect
  <pos> <face> playercount` selects it, operator-only, an unknown name refused by name with the
  carried list `(playercount)`).
- **The reading** is the server's online player count (`host.players().server_players().len()`),
  exact in `info` as `extradimensional east=playercount:1` (the aspect joins the `aspects` line
  as `east=playercount`) and clamped to the channel's 0..15 (`value 1; status active` at one
  harness player). The player count is shared across dimensions, as upstream's
  `getPlayerCount()` is.
- **Runtime (`src/runtime.rs`):** `ExtraDimensionalAspect` (`ALL`, `from_name`, `name`),
  `extra_dimensional_reading(aspect, players) -> u64`, `extra_dimensional_redstone_level(reading) -> u8`,
  `Part::ExtraDimensionalReader` + `PartSlots::extra_dimensional_reader_faces`; three new unit
  tests (`an_extra_dimensional_reader_is_a_known_saved_part`,
  `an_extra_dimensional_reader_selects_the_playercount_aspect`,
  `a_playercount_reading_is_the_exact_server_count_and_clamps_on_the_wire`), 135 -> 138 tests.
- **Carried assets:** item declaration (`minecraft:paper` template), `items/` definition, item
  model, block model, the two part textures, the five jar lang keys.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| Fourteen aspects: `playercount`, `random`, `ticktime` (integers), `tps` (double), `players` (list) | `playercount` only | the pin has the server player list (its length is the count); tick statistics (`ticktime`/`tps`) have no pin surface, `random` needs a server RNG read, `players` needs a per-player typed list read; all are refused by name (`ticktime` in e2e BH) |
| The aspect is picked in the part screen | saved `aspect_<face>` name set by the operator command; a placed part starts at `playercount` | the part screen is gap 3 |
| The part is drawn on the cable by the multipart renderer | saved in the cable's compound, no model on the cable (item model renders) | the slice-7 saved-flag encoding; the state census forbids a seventh state value |
| `part_extradimensional_reader` recipe uses `variable_transformer_input` | recipe not carried; item declared and harness-given | gap 1 (`variable_transformer_input`) |

### Port defect fixed (found and proven in this slice)

`/integrateddynamics part <pos> <face> <part>` replacing one saved-flag part with another (or
clearing a saved-flag face to `none`) cleared only the flag of the newly written part, leaving
the previous saved flag set — so a face that held the Audio Writer read back as audio_writer
after writing a new part flag (`run 51689983440`: `part east extradimensional_reader` replied
success, `parts` still said `east=audio_writer`). The slice fixes it with one shared
`clear_saved_part_flags` helper called before writing any saved flag and on every state-part
write, and `none` now clears the face even when the state property is already `none` (the
F-phase removal path). Proven in game: BH clears the Audio Writer face and reads back
`east=extradimensional_reader`, and F still removes the redstone reader and drops the channel
to 0 (`value 0; status inactive`). This is a port defect, not an upstream one.

### Coverage (slice 60)

| family in the jar | state | where |
|---|---|---|
| `part_extradimensional_reader` item declared, given and held x1 | **tested** | BH: `Gave 1 [Extra-Dimensional Reader]`, inventory parsed 1 |
| part placement on a cable face (saved flag `extradimensional_east`) + `parts` readback | **tested** | BH: `extradimensional_reader on the east side` reply + `parts ... east=extradimensional_reader` |
| aspect `playercount` selection and `aspects` readout | **tested** | BH: `Extra-Dimensional Reader at 197,101,2 (east): aspect playercount`, `aspects east=playercount` |
| playercount channel + exact readout (one harness player) | **tested** | BH: `value 1; status active`, `extradimensional east=playercount:1` |
| an uncarried extra-dimensional aspect refused by name (`ticktime`) | **tested** | BH: `unknown aspect (playercount)` |
| the invertible assertion | **tested** | `SELFTEST=BH`: `FAIL: BH (playercount channel): the cable's value is 1, expected 0 (selftest: must fail)` + `EXIT:1` (run 51713211432) |
| `part_extradimensional_reader` recipe | **not carried** | needs `variable_transformer_input` (gap 1) |
| aspects `random`, `ticktime` (integers), `tps` (double), `players` (list) | **not ported** | no server tick-statistics surface at the pin; `tps` needs the double typed path, `players` a per-player list read (the count is carried) |
| the part model on the cable | **not drawn** | saved-flag encoding (slice 7 precedent); item model renders |

### Red -> green (slice 60, hosted TDD)

1. **Red** run **51672305436**: `fmt.log` caught the new test's formatting (`EXIT:1`), unit not run.
2. **Red** run **51673308247** (formatting fixed): fmt `EXIT:0`; `unit.log` `EXIT:101` with 20
   compile errors for the new API (`E0599` `ExtraDimensionalReader` x5 and
   `extra_dimensional_reader_faces` x1, `E0433` `ExtraDimensionalAspect` x7, `E0425`
   `extra_dimensional_reading` x2 / `extra_dimensional_redstone_level` x3); e2e skipped by the
   ladder gate.
3. **Build iterations** (all mirrored under
   `ports/_shared/evidence/github-actions-probes/integrateddynamics/`):
   - 51674825506: fmt parse error (missing `),` in the overlay edit); fixed.
   - 51675861920: fmt diffs (three function wraps); fixed.
   - 51678113510: fmt `EXIT:0`; `E0599: no method named players found for &dyn Host` — the
     readout helper took `&dyn Host`; changed to `&dyn ServerHost` (the type `services.rs` puts
     `players()` on).
   - 51682665210: fmt `EXIT:0`, unit **138 passed**, clippy `needless_borrow` on `(&*host)` ->
     `(*host)`, `EXIT:101`.
   - 51685625746: ladder green, package identical 281,061 B; e2e failed at BH: `part ... east
     none` was refused when the state property was already `none` (`the part could not be set`).
   - 51689983440: ladder + package green; e2e failed at BH placement readback — the old
     `audio_writer` saved flag survived the new part flag (the port defect fixed above,
     `clear_saved_part_flags`).
   - 51694277838: fmt wrap after the helper edit.
   - 51695170364: ladder green, package identical **281,238 B** sha `d825ec4d…`; e2e failed at
     F (removing the redstone reader) — my `none` change had short-circuited the state-property
     write.
   - 51696486162: identical F failure (same bytes; confirmed regression, not a flake).
   - 51706653277: F green again (`|| part == Part::None` after always writing the property);
     e2e failed at BH readback because the harness read `parts` from a stale chat line before
     issuing `info`; fixed (`info` then `newest 'parts '`).
4. **Green (generic inversion)** run **51708763933** (push-triggered twin, branch
   `test/github-actions-integrateddynamics`): jobs `ladder=success e2e=success`; fmt `EXIT:0`;
   **138 passed, 0 failed**; clippy `EXIT:0` (0 warnings); package ×2 byte-identical **281,238 B**
   sha256 `864a92ffe91052560edfa88779febc0975861522f6067a3d1d259d9de8d3f956`
   (`BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e **PASS** + `EXIT:0`;
   inverted `SELFTEST=1` **FAIL** `H: the cable's value is 15, expected 14 (selftest, must fail)`
   + `EXIT:1`; `SHOT_GATE=PASS` (14 frames).
5. **Green (BH inversion — primary evidence)** run **51713211432**
   (`workflow_dispatch -f selftest_name=BH`, same branch bytes): jobs `ladder=success
   e2e=success`; fmt `EXIT:0`; **138 passed, 0 failed**; clippy `EXIT:0` (0 warnings); package ×2
   byte-identical **281,238 B** sha256 `864a92ff…`; check/fits `EXIT:0`; default e2e **PASS** +
   `EXIT:0`; inverted `SELFTEST=BH` **FAIL** `BH (playercount channel): the cable's value is 1,
   expected 0 (selftest: must fail)` + `EXIT:1`; `SHOT_GATE=PASS` (14 frames).

### In-game proof (slice 60, BH phase)

Hosted default e2e transcript (`run-51713211432/e2e-human.log`, lines 802–812):

```
== BH: an Extra-Dimensional Reader's playercount aspect reads the server's player count ==
  held extra-dimensional readers: 1
  Logic Cable at 197,101,2: none on the east side
  Logic Cable at 197,101,2: extradimensional_reader on the east side
  Logic Cable at 197,101,2: value 1; status active
  Logic Cable at 197,101,2: parts down=none,up=none,north=none,south=none,west=none,east=extradimensional_reader
  Extra-Dimensional Reader at 197,101,2 (east): aspect playercount
  Logic Cable at 197,101,2: value 1; status active
  Logic Cable at 197,101,2: aspects east=playercount
  Logic Cable at 197,101,2: extradimensional east=playercount:1
  Integrated Dynamics: unknown aspect (playercount)
```

(The `extradimensional_reader` is installed on the cable at 197,101,2 by clearing the Audio
Writer face and writing the saved flag; `extradimensional east=playercount:1` is the exact
unclamped readout and `value 1; status active` the channel clamp; the `unknown aspect
(playercount)` line is the `ticktime` refusal naming the carried aspect list.)
Hosted inverted leg (`run-51713211432/e2e-selftest.log`) ended:

```
FAIL: BH (playercount channel): the cable's value is 1, expected 0 (selftest: must fail)
EXIT:1
```

### Screenshots (run 51713211432)

14 frames captured in the default e2e leg (`SHOT_GATE=PASS`) and read-open against the parsed
assertions of their phases; the BH frame `extradimensional-reader.png` shows the reader cable
at 197,101,2 and the chat lines `extradimensional east=playercount:1`, `value 1; status active`,
`aspects east=playercount`, `parts ... east=extradimensional_reader` and the `ticktime` refusal
`unknown aspect (playercount)`. Hashes/verdicts recorded as text in
`ports/_shared/evidence/integrateddynamics/shots-51713211432/slice60-shots-verdict.txt`
(manifest `shots-51713211432/shots-manifest.txt`; the earlier green run 51708763933 had 14
frames too, also read-open and deleted); all PNGs deleted locally, 0 residual PNGs.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 14 frame(s), sha256 a6cc5637bea221d64181e3795e7980a8d5d369c4eb374706b8a75cb560d76b59, b524472d8d826834f723ff43cd8cae9d7204a1edda0b8d77a9fcfa1418021523, 26095fc10142c04764339054372bcac67d63a861e7b3f0618311abb885c0b959, 4c8499859e214f0433890b4ca97176a5c05a579f8831cc1cfadc5c0649ebfe33, 9e2235bac63792852698701d482cc198e72ef97a2f2b851b859061bf07d004d5, a67ce5b3a70fabbd4d96969589f2bcddca88434939dd7365e9225de5f336f8c2, 5fad0d3e6ea6fd7e362cdc1cb7f511936ad230b6048ab3c44e94e501e62f0b28, fbfec3d488f5eee743317c2466b8ceea24e247afcfc97d21163432bc57673888, de06ab96c156adcc73b6e7c6a04a826adb703cce013d977b6c57beb3982dbd51, 6a9f2bf2cef01e83bb58de9fa3558e9bfca99ca016a150a59912942df015cbb7, 6bbe4cded662427dbcd631112fb29540467762dae9de7fdbab296b443aef2ef9, 99e0f25638de2fbc93b742175162382fb6cadee87410b7f5ab5607a4c71c988c, cb119ec062c0602f34efb2092fb5e44ed3cf1d49b2cd56f3e95e0cab54c61acf, d68c8e605d2f2d8baecf6e80c364542d9ab7b508979c5cf119eae7ee92aab2e7, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Cloudflare release validation (0.2.49)

Published via `publish.py integrateddynamics 0.2.49` as **PR #4046**
(https://github.com/horizon-rust/horizon-mods/pull/4046, "Update integrateddynamics 0.2.49",
entry versions newest-first `0.2.49`, `0.2.48`, …), release tag `integrateddynamics-0.2.49`,
asset `integrateddynamics.hmod` 281,238 B sha256 `864a92ff…`. After the strict gates passed,
`ports/tools/cf-slice.sh validate-release integrateddynamics 0.2.49` (log
`ports/_shared/evidence/integrateddynamics-extradimensionalreader/cf-validate-release.log`):

ROUTE_DECISION backend=cloudflare kind=release_validation_result mod=integrateddynamics version=0.2.49 build=65205a32-165f-4421-aabc-595e2f6ed6eb trigger=push_event outcome=success version_id=857672ef-d415-4894-b254-d051d4035e63 sha256=864a92ffe91052560edfa88779febc0975861522f6067a3d1d259d9de8d3f956 size=281238
BUILD_UUID=65205a32-165f-4421-aabc-595e2f6ed6eb
VERSION_ID=857672ef-d415-4894-b254-d051d4035e63
LIVE_VALIDATION=PASS mod=integrateddynamics version=0.2.49 sha256=864a92ffe91052560edfa88779febc0975861522f6067a3d1d259d9de8d3f956 size_bytes=281238
EXIT:0

## Next slice

**The Extra-Dimensional Reader's `tps` double aspect** (`aspect.integrateddynamics.read.double.extradimensional.tps`,
"the average number of ticks per second over all worlds"; jar lang key present). Gate first:
grep the pin's SDK surface for a ticks-per-second / MSPT / tick-rate read (e.g. `host.diagnostics()`,
`ServerTick` or `level.tick_time`); if absent, record `blocked(no-tps-surface)` with the exact
greps and stay evidence-only. If present, it fits the existing reader shape with the double
typed bridge (slice 29's `TypedValue::Double`): place a `part_extradimensional_reader` on a cable
face, select `aspect <pos> east tps`, read the `info` readout `extradimensional east=tps:<value>`
through the double typed value path into a touching Variable Store, and assert `SELFTEST=BI`
demanding a different value fails naming the observed double. The recipe stays uncarried
(`variable_transformer_input`, gap 1). The remaining `random`/`ticktime`/`players` aspects stay
unported until a pin surface for server tick statistics / per-player list read exists.
