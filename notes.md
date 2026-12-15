# Integrated Dynamics → Horizon (slices 1–14)

Port of **Integrated Dynamics 1.38.2** (`CyclopsMC/IntegratedDynamics`, **MIT**
per the jar's `META-INF/neoforge.mods.toml`), Minecraft 1.21.1 NeoForge, from
the exact ATM10 jar: `integrateddynamics-1.21.1-neoforge-1.38.2.jar`,
**4,501,170 B**, SHA-1 `1a77cf34678dcdb3a11ab9695af6ce588e6fc600` (the pack
record's `modrinthHash`), SHA-256
`7dee30453f1e8972962108175cf46c09c7531ab273279888bf2162198d241198`.
Provenance, the jar inventory and the upstream behaviour:
[`FINDINGS.md`](FINDINGS.md). The jar is kept at
`ports/_shared/carry-work/integrateddynamics/`.

**Package version 0.2.14** — slice 14 (the menril chain minimum: the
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

## Next slice

Gap 6's first machine now that its block end exists: **the Squeezer
minimum** — upstream squeezes menril_log (and planks) into menril resin
fluid (`recipe/squeezer/base/menril_resin_logs.json`: 1 log → 1000 mB).
Gate first: the menril log as a declared plain block (same content form
slice 14 proved for the crystalized block; the tree itself stays
blocked(worldgen)), the squeezer block with a declared fluid buffer
carrying the squeezed resin (the slice 8 generator-buffer precedent for a
machine whose upstream output is a fluid push), and the resin fluid
surface at the pin. In-game assertion if expressible: insert one menril
log, tick to completion, read back exact `amount:1000` resin through a
facing Fluid Reader (empty differential first), SELFTEST inversion EXIT:1
naming observed, and every earlier leg (A–Y incl. the block cycle data)
green in the same run; absent a surface, stop `blocked(<symbol>)` keeping
0.2.14 green. The drying basin (resin → crystalized block) follows once
resin exists in game. String/list stay `blocked(typed-value: value-types)`.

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

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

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

Harness facts this leg taught (kept for the next slice):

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
- the World Reader carries the six aspects that fit a redstone level; the other
  eight stand (the long store type of slice 4 does not give the channel an exact
  long readout for `time`/`totaltime`), still `blocked(typed-value: value-types)`
  for the aspects whose types the store does not carry;
- the Variable Store holds one integer, boolean or long value (slices 3–4),
  written by the operator command (the logic programmer is
  `blocked(typed-value: logic-programmer)`; string/list stay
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
- `src/support.rs` carries 8 tests (the state-string parser, the cell budget, the
  chunk guard); the rest of the glue is exercised in game (the e2e).

## Changelog for the resubmission

> Version 0.2.14 adds slice 14, the menril chain minimum (gap 5): the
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
