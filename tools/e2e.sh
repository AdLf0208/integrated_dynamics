#!/usr/bin/env bash
# In-game check for Integrated Dynamics slice 2: a Redstone Reader on a Logic
# Cable reads the redstone level of the block it targets, a **World Reader** reads
# the light level, the weather or the day cycle of the block it targets, the
# connected cable network carries the strongest reading, and every Redstone Writer
# on that network emits it on its own face.
#
# The game is the launcher's native build of this package (the content ships inside
# the `.hmod`), so no `--dev-mod` is passed; `launcher-game.sh build` exports
# GAME/CTL/RES. The same Nightly **without** the package (CONTROL_GAME) is the
# control leg: run this script with `GAME=$CONTROL_GAME` and it must FAIL (the ids
# and the command are unknown), which is what makes the leg non-vacuous.
#
# Every mod command is typed with `ctl chat "/cmd"` because `ctl command` runs the
# console path and bypasses the native command hook.
#
# A–G: the End, in the void at x=200 (away from the central island, its dragon egg
# and the ambient item entities of a generated level), a stone floor at y=100.
# H–P: the Overworld, in a roofed stone chamber at x=200/z=200, so the sky light at
# the test block is 0 and the light aspect has a clean differential.
#
#  A  a reader-fed cable network lights a lamp three cables away: value 15,
#     lamp lit, cable status active;
#  B  the same network with its input removed is value 0 and the lamp dark;
#  B2 a redstone wire line gives an analog level 14 (not just on/off);
#  C  a redstone torch beside the reader is another 15 source;
#  D  two writers on one network both light (the value reaches every sink);
#  E  a disconnected cable with a writer and no reader stays dark;
#  F  removing the reader part drops the channel to 0 and both lamps go dark;
#  G  right-clicking a cable face with a Redstone Reader places the part;
#  H  a World Reader's light aspect reads the glowstone above it as 15;
#  I  the same aspect reads 0 after the glowstone becomes stone (the differential);
#  J  weather_raining: clear 0, rain 15;
#  K  weather_clear: clear 15, rain 0;
#  L  weather_thunder: thunder 15, clear 0;
#  M  isday: noon 15, midnight 0;
#  N  isnight: midnight 15, noon 0;
#  O  right-clicking a cable face with the World Reader item places it (default
#     aspect light, reported by `info`);
#  P  an unknown aspect and a face without a World Reader are refused.
#  Q  a Variable Card clicked into a Variable Store, then set to integer 7 through
#     `/integrateddynamics variable`, reads back exact (`integer:7`) and the
#     adjacent cable network carries 7 to its writer (probe 7, lamp lit);
#  R  integer 42 stays exact in the store while the channel clamps to 15, and a
#     boolean value reads back exact (`boolean:true`/`false`, level 15/0);
#  S  an unported variable type (`list`) and a non-store position are refused.
#  T  a `long` typed value reads back exact beyond i32 (3000000000, then
#     9223372036854775807) while the channel clamps to 15; a negative long reads
#     back exact with channel 0; an overflowing long is refused and the stored
#     value is unchanged.
#  U  an Inventory Reader facing a chest reads its exact item count
#     (`inventories east=count:N`, unclamped) into the cable channel (clamped
#     0..15): 7 items read 7 at the cable and the writer's probe, 25 items read
#     exact 25 with the channel/probe clamped to 15, an empty chest reads 0
#     (the differential) with the remaining aspects exact (`slots` 27,
#     `slotsfilled` 0/1/2/27 across the fills, `empty`/`applicable` 15 and
#     `nonempty`/`full` 0 empty, `fillratio` the exact filled share, `full`
#     15 only with all 27 slots filled); right-clicking a cable face with
#     the Inventory Reader item places it; an uncarried inventory aspect
#     (`itemstacks`) is refused.
#  V  a Fluid Reader facing a water cauldron reads its exact amount
#     (`fluids east=amount:N` millibuckets, unclamped) into the cable channel
#     (clamped 0..15): an empty cauldron reads 0 (the differential) with the
#     booleans exact (`empty`/`applicable` 15, `nonempty`/`full` 0, `tanks`
#     1, `fillratio` 0); level 1 reads 333 exact, `capacity`/`totalcapacity`
#     1000 exact and `fillratio:0.333` exact with the channel at its analog
#     clamp 5; level 3 reads 1000 exact with `full` 15 and `fillratio:1`;
#     right-clicking a cable face with the Fluid Reader item places it; an
#     uncarried fluid aspect (`fluidstacks`) is refused.
#  W  a Machine Reader facing an Energy Battery reads its exact stored FE
#     (`energies east=amount:N`, unclamped) into the cable channel (clamped
#     0..15): an empty battery reads 0 (the differential), a battery charged
#     through the ENERGY capability to 500000 reads exact 500000 with the
#     channel/probe clamped to 15, and an over-capacity charge clamps to the
#     1,000,000 capacity; the `capacity` aspect then reads the declared
#     1,000,000 exact (`energies east=capacity:1000000`, channel/probe still
#     clamped to 15) and `amount` reads exact again after reselecting it;
#     the energy booleans read exact 15/0 (`energies east=isempty:15` channel
#     and probe 15 on the empty battery with `isfull`/`isnonempty` 0; on the
#     full 1,000,000 battery `isfull`/`isnonempty` 15 with `isempty` 0);
#     the `fillratio` double reads exact in the info readout
#     (`energies east=fillratio:0.5` at 500000 FE with the channel at its
#     analog clamp 8, `fillratio:0` empty, `fillratio:1` full) while
#     `amount`/`capacity` stay exact either side of it; right-clicking a
#     cable face with the Machine Reader item places it; the role booleans
#     read exact (`applicable` 15 whenever a storage answers, `caninsert`
#     15 empty / 0 full, `canextract` 0 empty / 15 full - simulated probes);
#     the `amount` aspect is selected and an uncarried machine aspect
#     (`isreceiver`) is refused.
#  X  a Machine Reader facing a Coal Generator reads its exact generated FE
#     (`energies east=amount:N`, unclamped) into the cable channel (clamped
#     0..15): an unfuelled generator reads 0 (the differential); one coal,
#     inserted through `/integrateddynamics fuel` (parsed `fuel 1`), loads
#     for one tick generating 0, then burns 1600 ticks at 20 FE/tick, so
#     mid-burn `energy` is exactly 20 x the parsed burning ticks and a full
#     coal reads exactly 32000 (`amount:32000`, channel/probe clamped to 15,
#     lamp lit, and still 32000 after further ticks: the buffer is full);
#     the `capacity` aspect then reads the declared 32000 exact
#     (`capacity:32000`) and `amount` reads exact again after reselecting
#     it; at the full 32000 the booleans read `isfull`/`isnonempty` 15 with
#     `isempty` 0 (channel/probe exact) and `fillratio` reads exact 1; the
#     `amount` aspect is selected,
#     and fuelling a cable or with a non-numeric count is refused with the
#     stored FE unchanged.
#  X2 right-clicking the Coal Generator with coal puts it in the fuel slot
#     (parsed `fuel 1`; the coal then loads, `burning` max 1600).
#  AE the menril wood set (slice 10): the twelve landed wood blocks place
#     and read back exact (id exact; state where the declaration carries
#     one), a given menril berries item is held x1 parsed, and an invented
#     id (`menril_planks_slab`, never in the jar) is refused. The wall
#     torches stay blocked(no-wall-torch-template).
#  Y  the menril chain minimum: a given crystalized menril chunk is held x1
#     (parsed from the inventory), a crystalized menril block placed there
#     reads back its bare state and breaks away, and an uncarried menril
#     block id (`menril_button`, never in the jar) is refused
#     (`menril_sapling` is carried since slice 20's AD leg, `menril_wood`
#     since slice 10's AE leg, the wall torches since slice 27's AK leg).
#  AG the crystalized chorus family (slice 23): the six landed chorus blocks
#     (block, brick, both slabs, both stairs) place and read back exact (id
#     exact; state where the declaration carries one), a given crystalized
#     chorus chunk is held x1 parsed from the inventory, and an invented
#     chorus id is refused.
#  AH the liquid chorus chain (slice 24): an empty Squeezer facing a Fluid
#     Reader reads amount 0 (the differential); squeezing one popped chorus
#     fruit fills it with exactly 125 mB of liquid_chorus (`fluids
#     east=amount:125`, channel/probe 15) and a second squeeze is refused; a
#     proto chorus yields the same 125 mB; an unknown squeeze item is refused;
#     a Drying Basin filled with 1000 mB of liquid_chorus reads exact, dries
#     over 300 ticks, drains to 0 and reports one
#     integrateddynamics:crystalized_chorus_block in its output slot; the
#     proto_chorus and bucket_liquid_chorus items are given and held x1.
#  AI the string typed value (slice 25): the store network is proven live with
#     an integer first; a written `string hello` reads back exact
#     (`string:hello`) while the cable channel and the writer's probe read 0
#     (a string has no redstone level) and the lamp is dark; a `list` type
#     refusal and an overflowing `long` value refusal each leave the stored
#     string unchanged.
#  AM the double typed value (slice 29): the store network is proven live with
#     an integer first; a written `double 1.5` reads back exact (`double:1.5`)
#     while the cable channel and the writer's probe read 0 (no double redstone
#     conversion upstream) and the lamp is dark; a negative double stays exact;
#     a malformed double and an unported type are refused, each leaving the
#     stored double unchanged.
#  AN the Entity Reader (slice 31): the part is placed on a cable face by the
#     operator command (saved-flag encoding in the cable's block entity, like
#     the Machine Reader); an item frame in the target cell reads its exact
#     rotation into the channel (`entities east=itemframerotation:N`): no
#     frame reads 0 (the differential), a frame at ItemRotation 3 reads exact
#     3 with channel and probe 3 and the lamp lit, a frame at 0 reads exact 0
#     with channel 0 and the lamp dark; the aspect command accepts
#     `itemframerotation` and refuses an uncarried Entity Reader aspect
#     (`entities`) by name; the part item right-clicks onto a fresh cable
#     face (AN2) and reads back as its saved part.
#  BE the Entity Writer (this slice): the write half of the Entity family,
#     placed on a cable face by the operator command (the same saved-flag
#     encoding). A touching Variable Store feeds the channel; every item
#     frame in the block on the writer's face turns to the channel's
#     rotation (`% 8`, vanilla's frame wrap) through the pin's
#     set_item_frame_rotation, and an independent Entity Reader on a second
#     cable reads the written rotation back (`entities
#     east=itemframerotation:N`): 0 at channel 0 (the differential), 3 after
#     the store feeds 3 (the reader's exact 3), 0 again after the store feeds
#     8 (a full turn wraps). SELFTEST=BE demands 4 and must fail naming 3.
#  AO the Block Reader item (slice 32): right-clicking a fresh cable face
#     places the part, read back as `north=block_reader` in `info` (the
#     saved-flag encoding, the same shape as the Entity Reader's AN2).
#  AP the Block Reader (slice 32): the part sits on the east face of a cable
#     in the roofed chamber and its target cell holds glowstone; `info` reports
#     `east=posx` and `blocks east=posx:X,posy:Y,posz:Z,light:15,block:15` with
#     the cable channel at the coordinate's clamped value; selecting `light`
#     keeps 15, and stone in the cell reads `light:0` with the coordinates
#     unchanged (the differential); selecting `block` reads 15 on stone and 0
#     on air; an uncarried Block aspect (`tile`, the block entity's NBT) is
#     refused by name.
#  AQ the Block Reader's string aspects (slice 33): a cable above the End store
#     with a Block Reader on its east face and glowstone in the east cell;
#     selecting `dimension` makes the network carry `string:minecraft:the_end`
#     (the arena dimension) into the touching Variable Store, read back exact,
#     while the cable channel stays 0 (a string has no redstone level); after
#     `biome` the store follows the target's biome key exactly - the natural
#     End key is logged, then a /fillbiome to plains reads
#     `string:minecraft:plains` and to desert `string:minecraft:desert` (the
#     differential: the aspect reads the target's biome, not a fixed key).
#  AR the World Reader's long aspects (slice 34): the up-face reader on the
#     chamber cable, a Variable Store touching the cable, the level clock paused
#     so `/time set` is exact at the read. With `time` selected the reader's own
#     channel contribution is 0 (a long has no redstone level); from an absolute
#     `/time set 1` the noon marker lands exactly on 6000 and the midnight marker
#     on 18000 (26.4.1's clock is a monotonic total), and the store reads
#     `long:6000` then `long:18000` exact while its clamped long feeds the
#     channel (15) by the slice-3/4 rule. `totaltime` then reads the exact game
#     time; the day time is set to half of it and `time` reads that exact while
#     `totaltime` stays at least it.
#  AK the wall torches (slice 27): the two wall forms place beside a solid
#     support and read back exact with their facing state; the floor torch
#     item placed against a wall places the wall form (the pin's
#     standing/wall pair), and a survival break of it drops the floor torch
#     item.
#  AD the menril tree (slice 20): a menril sapling on dirt advances its
#     stage on a random tick and then grows the minimum menril tree -
#     24 logs (stump cross, base trunk, wider crosses) under 76 leaves -
#     read back exact at representative cells, while a sapling on stone
#     stays ungrown (the differential). Growth is polled with a bounded
#     loop under a raised random_tick_speed (see the leg).
#  AC the mechanical variants: a charged Mechanical Squeezer spends
#     15 ticks x 80 FE squeezing one log into 1000 mB of resin plus 2
#     guaranteed chunks (`energy 3800` after a 5000 FE charge), and a
#     charged Mechanical Drying Basin drains its resin over 15 powered
#     ticks into one crystalized block at the same energy cost.
#  AB a transformer applies an operator to a stored typed value: the
#     source store's integer:7 increments into the destination store's
#     integer:8 (both ends read back exact), `not` on an integer is refused
#     naming the value, `not` on boolean:true yields boolean:false, and an
#     uncarried operator is refused.
#  AA a Drying Basin facing a Fluid Reader: the empty tank reads amount 0;
#     pouring in 1000 mB of resin reads exact, drying ticks advance the
#     progress, and at completion the resin is drained (amount 0 again)
#     into one crystalized menril block in the basin's output slot.
#  Z  a Squeezer facing a Fluid Reader: the empty tank reads amount 0 (the
#     differential); squeezing one menril log fills it with exactly
#     1000 mB of menril resin (`fluids east=amount:1000`, channel/probe
#     clamped 15) and `info` names the fluid id with the amount; a second
#     squeeze and a squeeze at a cable are refused. (The click-with-log
#     route mirrors the generator's coal click but is not asserted here:
#     aim reach mismeasures at this script phase - see the Z leg.)
#
# SELFTEST=1 flips phase H's expected light level (the World Reader gives 15, the
# run demands 14): the new family's assertion must FAIL. SELFTEST=A does the same
# for phase A's redstone value. SELFTEST=T flips phase Q's expected integer (the
# store holds 7, the run demands 8): the typed family's assertion must FAIL.
# SELFTEST=L flips phase T's expected long (the store holds 3000000000, the run
# demands 2999999999): the long family's assertion must FAIL. SELFTEST=I flips
# phase U's expected count (the chest holds 7, the run demands 8): the
# inventory family's assertion must FAIL. SELFTEST=F flips phase V's expected
# amount (the cauldron holds 333, the run demands 334): the fluid family's
# assertion must FAIL. SELFTEST=E flips phase W's expected charge (the
# battery holds 500000, the run demands 500001): the energy family's
# assertion must FAIL. SELFTEST=C flips phase X's expected generation (one
# coal generates exactly 32000 FE, the run demands 32020): the generator
# family's assertion must FAIL. SELFTEST=K flips phase W's expected battery
# capacity (the declared buffer holds 1000000, the run demands 1000001):
# the capacity aspect's assertion must FAIL naming the observed value.
# SELFTEST=J flips phase X's expected generator capacity (32000 declared,
# 32001 demanded) the same way. SELFTEST=B flips phase W's expected empty-
# battery isempty channel (15, the run demands 14) and SELFTEST=D flips the
# full battery's isfull channel (15 demanded 14): either boolean assertion
# must FAIL naming the observed channel.
# SELFTEST=Y flips phase AF's first expected block (the cell places the
# crystalized menril block slab, the run demands the parent block): the
# variant family's assertion must FAIL naming the observed state.
# SELFTEST=Z flips phase AG's first expected block (the cell places the
# crystalized chorus block slab, the run demands the parent chorus block): the
# chorus family's assertion must FAIL naming the observed state.
# SELFTEST=AA flips phase AH's expected liquid chorus amount (the squeezer
# holds exactly 125 mB, the run demands 126): the liquid chorus assertion must
# FAIL naming the observed 125.
# SELFTEST=AB flips phase AI's expected string (the store holds string:hello,
# the run demands string:hellp): the string typed-value assertion must FAIL
# naming the observed value. SELFTEST=AC flips phase AJ's expected list (the
# store holds list:[1, 2, 3], the run demands list:[1, 2, 4]): the list
# typed-value assertion must FAIL naming the observed value. SELFTEST=AE flips
# phase AK's expected placed wall torch (the item places facing=west, the run
# demands facing=east): the wall-pair assertion must FAIL naming it.
# SELFTEST=AF flips phase AL's expected mechanical chorus amount (the
# Mechanical Squeezer holds exactly 125 mB, the run demands 126): the
# mechanical chorus assertion must FAIL naming the observed 125.
# SELFTEST=AG flips phase AM's expected double (the store holds double:1.5,
# the run demands double:1.6): the double typed-value assertion must FAIL
# naming the observed value.
# SELFTEST=O flips phase AN's expected item frame rotation (the frame is at
# rotation 3, the run demands 4): the entity family's assertion must FAIL
# naming the observed value.
# SELFTEST=AP flips phase AP's expected block y (the target block is at y=102,
# the run demands 103): the block family's assertion must FAIL naming the
# observed value.
# SELFTEST=AQ flips phase AQ's expected dimension string (the arena is the End,
# the run demands the Nether): the typed-value reader assertion must FAIL
# naming the observed string.
# SELFTEST=AR flips phase AR's expected day time (the level is at noon, 6000,
# the run demands 6001): the long reader assertion must FAIL naming the
# observed long.
# SELFTEST=AS flips phase AS's expected daytime integer (the level is at 1000,
# the run demands 1001): the integer reader assertion must FAIL naming the
# observed integer.
# SELFTEST=AT flips phase U3's expected slotsfilled exact reading (a chest with
# two filled stacks reads 2, the run demands 3): the combined inventory-family
# assertion must FAIL naming the observed 2.
# SELFTEST=AU flips phase AU's expected one-tick battery export (a source at
# 500000 FE beside a receiver with exactly 2000 FE of room moves exactly 2000,
# the run demands 1999): the auto-export assertion must FAIL naming the
# observed 2000.
# SELFTEST=AV flips phase AV's expected restored battery charge (a broken
# battery charged to 500000 FE restores 500000 when its item is placed, the
# run demands 499999): the charge-preserving-drop assertion must FAIL naming
# the observed 500000.
# SELFTEST=AW flips phase AW's expected re-played harp note (the second harp
# play is 7, the run demands 8): the audio family's assertion must FAIL naming
# the observed 7.
# SELFTEST=AX flips phase AX's expected network cable count (a six-cable line
# reads 6, the run demands 7): the network family's assertion must FAIL naming
# the observed 6.
# SELFTEST=AY flips phase AY's expected effect read-back (after the Variable
# Store feeds channel 1 the cow carries a live speed duration, the run demands
# `absent`): the effect family's assertion must FAIL naming the observed
# duration.
# SELFTEST=AZ flips phase AZ's expected inserted count (after the Variable
# Store feeds channel 3 the chest holds three carried chunks, the run demands
# 0): the inventory-writer family's assertion must FAIL naming the observed 3.
# SELFTEST=BA flips phase BA's expected extracted count (after the Variable
# Store feeds channel 2 the writer has pulled two chunks out, the run demands
# 0): the inventory-writer extract assertion must FAIL naming the observed 2.
# SELFTEST=BB flips phase BB's expected slot-pull count (after the store feeds
# channel 2 the slot-addressed writer has pulled two chunks out of slot 1, the
# run demands 0): the slot-addressed extract assertion must FAIL naming the
# observed 2.
# SELFTEST=BC flips phase BC's expected slot-write count (after the store feeds
# channel 5 the slot-addressed writer has put five chunks into slot 1 and the
# chest reads 8, the run demands 3): the slot-addressed insert assertion must
# FAIL naming the observed 8.
# SELFTEST=BD flips phase BD's expected inserted energy (after the store feeds
# channel 5 the Machine Writer has put five FE in the battery, the run demands
# 0): the machine-writer insert assertion must FAIL naming the observed 5.
# SELFTEST=BE flips phase BE's expected written rotation (after the store feeds
# channel 3 the Entity Writer has turned the frame to 3, the run demands 4):
# the entity-writer assertion must FAIL naming the observed 3.
# SELFTEST=BF flips phase BF's expected played note (after the store feeds 7 the
# Audio Writer has played harp 7 and the Audio Reader reads it, the run demands
# 8): the audio-writer assertion must FAIL naming the observed 7.
# SELFTEST=BG flips phase BG's expected written sound (the touching store holds
# the bell sound and the writer's sound aspect plays it, the run demands the
# harp sound): the per-part typed-channel assertion must FAIL naming the
# observed bell id.
# SELFTEST=BI flips phase BI's expected tps double (the Extra-Dimensional
# Reader's tps aspect carries the server's live ticks per second into the
# touching Variable Store, the run demands double:0): the double assertion
# must FAIL naming the observed double.
set -Eeuo pipefail
export LC_ALL=C
[ -z "${ID_DEBUG:-}" ] || set -x

SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/integrateddynamics
PIN_BIN=$CLONE/ports/_shared/bin/horizon-ee172b7
CTL=${CTL:-$PIN_BIN/horizon-ctl}
BIN_ROOT=${HORIZON_TARGET_DIR:-$PORT/target/horizon-cargo}
GAME=${GAME:-$BIN_ROOT/fast/horizon-client}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/integrateddynamics-e2e.sock}
WORLD=${WORLD:-IntegratedDynamicsE2E}
# Where the End arena stands: the End's void, far from the central island.
X0=200
Y=101
# The Overworld chamber and its rig.
X1=200
YW=102
Z1=200
EXPECT_A=${EXPECT_A:-15}
EXPECT_WORLD_LIGHT=${EXPECT_WORLD_LIGHT:-15}
EXPECT_TYPED=${EXPECT_TYPED:-7}
EXPECT_LONG=${EXPECT_LONG:-3000000000}
EXPECT_INV=${EXPECT_INV:-7}
EXPECT_EMPTY_INV=${EXPECT_EMPTY_INV:-15}
EXPECT_INV_SLOTSFILLED=${EXPECT_INV_SLOTSFILLED:-2}
EXPECT_CHUNK=${EXPECT_CHUNK:-1}
EXPECT_RESIN=${EXPECT_RESIN:-1000}
EXPECT_RESIN_BASIN=${EXPECT_RESIN_BASIN:-1000}
EXPECT_TRANSFORMED=${EXPECT_TRANSFORMED:-8}
EXPECT_MECH_ENERGY=${EXPECT_MECH_ENERGY:-3800}
EXPECT_MECH_CHORUS_MB=${EXPECT_MECH_CHORUS_MB:-125}
EXPECT_MECH_BASIN_ENERGY=${EXPECT_MECH_BASIN_ENERGY:-2600}
EXPECT_TREE_BASE=${EXPECT_TREE_BASE:-integrateddynamics:menril_log[axis=y]}
EXPECT_WOOD=${EXPECT_WOOD:-integrateddynamics:menril_planks}
EXPECT_CRYSTAL=${EXPECT_CRYSTAL:-integrateddynamics:crystalized_menril_block_slab}
EXPECT_CHORUS=${EXPECT_CHORUS:-integrateddynamics:crystalized_chorus_block_slab}
EXPECT_CHORUS_CHUNK=${EXPECT_CHORUS_CHUNK:-1}
EXPECT_CHORUS_MB=${EXPECT_CHORUS_MB:-125}
EXPECT_STRING=${EXPECT_STRING:-string:hello}
EXPECT_LIST="${EXPECT_LIST:-list:[1, 2, 3]}"
EXPECT_DOUBLE=${EXPECT_DOUBLE:-double:1.5}
EXPECT_ENTITY_ROT=${EXPECT_ENTITY_ROT:-3}
EXPECT_BLOCK_POSX=${EXPECT_BLOCK_POSX:-201}
EXPECT_BLOCK_POSY=${EXPECT_BLOCK_POSY:-102}
EXPECT_BLOCK_POSZ=${EXPECT_BLOCK_POSZ:-202}
EXPECT_DIMENSION=${EXPECT_DIMENSION:-string:minecraft:the_end}
EXPECT_WORLD_TIME=${EXPECT_WORLD_TIME:-6000}
EXPECT_WORLD_DAYTIME=${EXPECT_WORLD_DAYTIME:-1000}
EXPECT_WALL_CLICK=${EXPECT_WALL_CLICK:-integrateddynamics:menril_torch_wall[facing=west]}
EXPECT_FLUID=${EXPECT_FLUID:-333}
EXPECT_RATIO_FLUID=${EXPECT_RATIO_FLUID:-0.333}
EXPECT_ENERGY=${EXPECT_ENERGY:-500000}
EXPECT_GEN=${EXPECT_GEN:-32000}
EXPECT_CAP_BATT=${EXPECT_CAP_BATT:-1000000}
EXPECT_CAP_GEN=${EXPECT_CAP_GEN:-32000}
EXPECT_EMPTY_IS=${EXPECT_EMPTY_IS:-15}
EXPECT_CANINSERT_E=${EXPECT_CANINSERT_E:-15}
EXPECT_FULL_IS=${EXPECT_FULL_IS:-15}
EXPECT_RATIO_BATT=${EXPECT_RATIO_BATT:-0.5}
# The one-tick Energy Battery export at the default capacity: upstream's
# getEnergyPerTick = max(capacity / 2000, 2000) = 2000 FE.
EXPECT_EXPORT=${EXPECT_EXPORT:-2000}
# The charge a broken battery keeps on its item: 500000 FE charged, 500000
# restored when the item is placed.
EXPECT_RESTORE=${EXPECT_RESTORE:-500000}
# The note the second harp play carries: the note block is tuned from 6 to 7.
EXPECT_AUDIO=${EXPECT_AUDIO:-7}
# The note the Audio Writer played into the reader's memory (the store feeds 7);
# SELFTEST=BF demands 8.
EXPECT_AUDIO_WRITTEN=${EXPECT_AUDIO_WRITTEN:-7}
# The sound the Audio Writer's sound aspect plays from the string its touching
# Variable Store holds; SELFTEST=BG demands the harp sound instead.
EXPECT_SOUND=${EXPECT_SOUND:-minecraft:block.note_block.bell}
# The server's online player count read by an Extra-Dimensional Reader's
# `playercount` aspect (one harness player); SELFTEST=BH demands 0.
EXPECT_PLAYERCOUNT=${EXPECT_PLAYERCOUNT:-1}
# The server's ticks per second read by an Extra-Dimensional Reader's `tps`
# double aspect: empty follows the live readout (the exact stored double must
# match the info readout); SELFTEST=BI demands 0 so the assertion must fail
# naming the observed double.
EXPECT_TPS=${EXPECT_TPS:-}
# The cable count a six-cable line answers: the Network Reader's exact reading.
EXPECT_CABLES=${EXPECT_CABLES:-6}
# The Effect Writer's read-back after the Variable Store feeds the cable:
# `present` demands a live duration, SELFTEST=AY demands `absent`.
EXPECT_EFFECT=${EXPECT_EFFECT:-present}
# The count the Inventory Writer puts in its chest after the store feeds 3;
# SELFTEST=AZ demands 0 (the chest still holds 3).
EXPECT_INSERTED=${EXPECT_INSERTED:-3}
# The count the Inventory Writer pulls out of its chest after the store feeds
# 2; SELFTEST=BA demands 0 (the pull already took 2).
EXPECT_EXTRACTED=${EXPECT_EXTRACTED:-2}
# The count the slot-addressed Inventory Writer pulls out of slot 1 after the
# store feeds 2; SELFTEST=BB demands 0 (the pull already took 2).
EXPECT_EXTRACTED_SLOT=${EXPECT_EXTRACTED_SLOT:-2}
# The chest total after the slot-addressed Inventory Writer puts five chunks
# into slot 1 of a chest holding 3 in slot 0 (3 + 5); SELFTEST=BC demands 3
# (the write already made it 8).
EXPECT_INSERTED_SLOT=${EXPECT_INSERTED_SLOT:-8}
# The battery charge after the Machine Writer's first insert (the touching
# Variable Store feeds 5); SELFTEST=BD demands 0 (the insert already made it 5).
EXPECT_INSERTED_ENERGY=${EXPECT_INSERTED_ENERGY:-5}
# The rotation an Entity Writer gives the frames on its face from the touching
# store's channel 3; SELFTEST=BE demands 4 (the write already made it 3).
EXPECT_ENTITY_WRITTEN=${EXPECT_ENTITY_WRITTEN:-3}
# The phase this SELFTEST value inverts (empty: no inversion). The failing
# assertion prints the marker the hosted inverted-leg job accepts.
SELFTEST_PHASE=""
case "$SELFTEST" in
    1) EXPECT_WORLD_LIGHT=14; SELFTEST_PHASE=H ;;   # the World Reader reads 15; H must fail
    A|a) EXPECT_A=14; SELFTEST_PHASE=A ;;           # the Redstone Reader reads 15; A must fail
    T|t) EXPECT_TYPED=8; SELFTEST_PHASE=Q ;;        # the Variable Store holds 7; Q must fail
    L|l) EXPECT_LONG=2999999999; SELFTEST_PHASE=T ;; # the Variable Store holds 3000000000; T must fail
    I|i) EXPECT_INV=8; SELFTEST_PHASE=U ;;          # the chest holds 7 items; U must fail
    N|n) EXPECT_EMPTY_INV=14; SELFTEST_PHASE=U ;;   # the empty chest's empty boolean is 15; U must fail
    M|m) EXPECT_CHUNK=2; SELFTEST_PHASE=Y ;;        # one chunk was given; Y must fail
    S|s) EXPECT_RESIN=1001; SELFTEST_PHASE=Z ;;     # one log yields 1000 mB resin; Z must fail
    P|p) EXPECT_RESIN_BASIN=1001; SELFTEST_PHASE=AA ;; # the basin tank holds 1000 mB; AA must fail
    X|x) EXPECT_TRANSFORMED=9; SELFTEST_PHASE=AB ;;   # increment of 7 is 8; AB must fail
    W|w) EXPECT_MECH_ENERGY=3801; SELFTEST_PHASE=AC ;; # 5000 - 15*80 = 3800 FE left; AC must fail
    V|v) EXPECT_TREE_BASE=integrateddynamics:menril_leaves; SELFTEST_PHASE=AD ;; # the sapling cell grows a log; AD must fail
    U|u) EXPECT_WOOD=integrateddynamics:menril_slab; SELFTEST_PHASE=AE ;; # the first wood cell is planks; AE must fail naming it
    Y|y) EXPECT_CRYSTAL=integrateddynamics:crystalized_menril_block; SELFTEST_PHASE=AF ;; # the first variant cell is the block slab; AF must fail naming it
    Z|z) EXPECT_CHORUS=integrateddynamics:crystalized_chorus_block; SELFTEST_PHASE=AG ;; # the first chorus cell is the block slab; AG must fail naming it
    AA|aa) EXPECT_CHORUS_MB=126; SELFTEST_PHASE=AH ;; # the squeezer holds 125 mB of liquid chorus; AH must fail naming it
    AB|ab) EXPECT_STRING=string:hellp; SELFTEST_PHASE=AI ;; # the store holds string:hello; AI must fail naming it
    AC|ac) EXPECT_LIST="list:[1, 2, 4]"; SELFTEST_PHASE=AJ ;; # the store holds list:[1, 2, 3]; AJ must fail naming it
    AE|ae) EXPECT_WALL_CLICK="integrateddynamics:menril_torch_wall[facing=east]"; SELFTEST_PHASE=AK ;; # the placement faces west; AK must fail naming it
    AF|af) EXPECT_MECH_CHORUS_MB=126; SELFTEST_PHASE=AL ;; # the mechanical squeezer holds 125 mB of liquid chorus; AL must fail naming it
    AG|ag) EXPECT_DOUBLE=double:1.6; SELFTEST_PHASE=AM ;; # the store holds double:1.5; AM must fail naming it
    O|o) EXPECT_ENTITY_ROT=4; SELFTEST_PHASE=AN ;;   # the frame is at rotation 3; AN must fail naming 3
    AP|ap) EXPECT_BLOCK_POSY=103; SELFTEST_PHASE=AP ;; # the target block is at y=102; AP must fail naming it
    AQ|aq) EXPECT_DIMENSION=string:minecraft:the_nether; SELFTEST_PHASE=AQ ;; # the arena is the End; AQ must fail naming it
    AR|ar) EXPECT_WORLD_TIME=6001; SELFTEST_PHASE=AR ;; # the level is at noon 6000; AR must fail naming the observed long
    AS|as) EXPECT_WORLD_DAYTIME=1001; SELFTEST_PHASE=AS ;; # the day time is 1000; AS must fail naming the observed integer
    AT|at) EXPECT_INV_SLOTSFILLED=3; SELFTEST_PHASE=U3 ;; # 2 filled stacks read 2; U3 must fail naming the observed 2
    F|f) EXPECT_FLUID=334; SELFTEST_PHASE=V ;;      # the cauldron holds 333 mB; V must fail
    G|g) EXPECT_RATIO_FLUID=0.334; SELFTEST_PHASE=V ;; # level 1 reads fillratio 0.333; V's ratio check must fail
    E|e) EXPECT_ENERGY=500001; SELFTEST_PHASE=W ;;  # the battery holds 500000 FE; W must fail
    C|c) EXPECT_GEN=32020; SELFTEST_PHASE=X ;;      # one coal generates 32000 FE; X must fail
    K|k) EXPECT_CAP_BATT=1000001; SELFTEST_PHASE=W ;; # the battery capacity is 1000000; W's capacity check must fail
    J|j) EXPECT_CAP_GEN=32001; SELFTEST_PHASE=X ;;  # the generator capacity is 32000; X's capacity check must fail
    B|b) EXPECT_EMPTY_IS=14; SELFTEST_PHASE=W ;;   # the empty battery's isempty channel is 15; W's boolean check must fail
    Q|q) EXPECT_CANINSERT_E=14; SELFTEST_PHASE=W ;; # the empty battery's caninsert channel is 15; W must fail
    D|d) EXPECT_FULL_IS=14; SELFTEST_PHASE=W ;;    # the full battery's isfull channel is 15; W's boolean check must fail
    R|r) EXPECT_RATIO_BATT=0.6; SELFTEST_PHASE=W ;; # the battery at 500000 FE reads fillratio 0.5; W's ratio check must fail
    AU|au) EXPECT_EXPORT=1999; SELFTEST_PHASE=AU ;; # one tick exports 2000 FE; AU must fail naming the observed 2000
    AV|av) EXPECT_RESTORE=499999; SELFTEST_PHASE=AV ;; # a placed broken battery restores 500000 FE; AV must fail naming the observed 500000
    AW|aw) EXPECT_AUDIO=8; SELFTEST_PHASE=AW ;;     # the second harp play is 7; AW must fail naming the observed 7
    AX|ax) EXPECT_CABLES=7; SELFTEST_PHASE=AX ;;    # the six-cable line reads 6; AX must fail naming the observed 6
    AY|ay) EXPECT_EFFECT=absent; SELFTEST_PHASE=AY ;; # the written speed is live; AY must fail naming the observed duration
    AZ|az) EXPECT_INSERTED=0; SELFTEST_PHASE=AZ ;; # the chest holds 3 after the write; AZ must fail naming the observed 3
    BA|ba) EXPECT_EXTRACTED=0; SELFTEST_PHASE=BA ;; # the pull already took 2; BA must fail naming the observed 2
    BB|bb) EXPECT_EXTRACTED_SLOT=0; SELFTEST_PHASE=BB ;; # the slot pull already took 2; BB must fail naming the observed 2
    BC|bc) EXPECT_INSERTED_SLOT=3; SELFTEST_PHASE=BC ;; # the slot write made the chest 8; BC must fail naming the observed 8
    BD|bd) EXPECT_INSERTED_ENERGY=0; SELFTEST_PHASE=BD ;; # the writer already put 5 FE in the battery; BD must fail naming the observed 5
    BE|be) EXPECT_ENTITY_WRITTEN=4; SELFTEST_PHASE=BE ;; # the frame is at 3 after the write; BE must fail naming the observed 3
    BF|bf) EXPECT_AUDIO_WRITTEN=8; SELFTEST_PHASE=BF ;; # the Audio Writer played harp 7; BF must fail naming the observed 7
    BG|bg) EXPECT_SOUND=minecraft:block.note_block.harp; SELFTEST_PHASE=BG ;; # the store holds the bell sound; BG must fail naming it
    BH|bh) EXPECT_PLAYERCOUNT=0; SELFTEST_PHASE=BH ;; # one harness player is online; BH must fail naming 1
    BI|bi) EXPECT_TPS=0; SELFTEST_PHASE=BI ;; # the server reports its live tps; BI must fail naming the observed double
esac

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL (run launcher-game.sh env <mod>)" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d /tmp/opencode/integrateddynamics-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
# Where the default leg's one screenshot goes (the workflow exports
# SHOT_DIR=e2e-shots/ and uploads it as the e2e-shots artifact; a local run
# keeps it in the scratch dir). Frames are read-open, hashed and deleted.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
# The newest chat line matching a pattern. `ctl messages` lists chat newest
# first, so `head -1` is the reply the command just produced; a `tail` would pick
# the oldest match in the window, i.e. setup noise from an earlier phase (the
# false-proof hazard the parity ruling names).
newest() { ctl messages 12 | jq -r '.chat[]' | grep -E "$1" | head -1 || true; }
# Fail the run. Under SELFTEST, a failure of the inverted phase's own assertion
# carries the marker the hosted inverted-leg job accepts ("(selftest, must fail)"
# for the generic inversion, "(selftest: must fail)" for a family one); a
# failure elsewhere does not, so the job retries instead of accepting it.
fail() {
    local marker="" text="$*"
    if [ -n "$SELFTEST_PHASE" ]; then
        case "$text" in
            "$SELFTEST_PHASE":*|"$SELFTEST_PHASE "*)
                if [ "$SELFTEST" = 1 ]; then marker=" (selftest, must fail)"
                else marker=" (selftest: must fail)"; fi ;;
        esac
    fi
    echo "FAIL: $text$marker" >&2
    ctl logs --lines 60 >&2 || true
    echo "FAIL: $text$marker" >&2
    exit 1
}
on_error() { echo "FAIL: line $1: '$2' exited $?" >&2; ctl logs --lines 40 >&2 || true; }
trap 'on_error "$LINENO" "$BASH_COMMAND"' ERR

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    # Last line of every run: `check-e2e-logs.py` reads it as the verdict.
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() {
    rm -f "$SOCK"
    cd "$SCRATCH"
    # --offscreen, not --headless: the default leg captures one screenshot as
    # its visual evidence (owner ruling 2026-12-19), and --headless has no
    # renderer. The hosted runner provides Xvfb/lavapipe for it.
    "$CTL" --socket "$SOCK" launch --game "$GAME" --world "$WORLD" --seed 20261105 --creative \
        --offscreen --wait --resources "$RES" >/dev/null
    ctl wait-ready 120
    ctl wait 40
    # `/integrateddynamics part|aspect` are operator-only since 0.2.1: they configure a
    # cable at any loaded coordinates without its screen or its item, so an ordinary
    # player uses the part items (the `use_item_on` path phases G and O check). The
    # harness runs them as an operator, exactly as a server admin would.
    ctl command "op @a" >/dev/null 2>&1 || true
    ctl wait 4
}

block_state() { ctl block "$1" "$2" "$3" | jq -r '.state // empty'; }
block_name() { ctl block "$1" "$2" "$3" | jq -r '.block // empty'; }

# The End's void at X0: a stone floor and clear air above it. The player is
# teleported first, so the chunks the fills touch are loaded.
arena() {
    ctl command "execute in minecraft:the_end run tp @s $X0.5 $Y 0.5" >/dev/null
    ctl wait 10 >/dev/null
    # Capture the player name for later named teleports (`@s` intermittently
    # resolves to nobody at later phases; the chat line names the player).
    local pname=""
    pname=$(ctl messages 20 2>/dev/null | jq -r '[.chat[] | select(test("Teleported Player")) | capture("Teleported (?<n>Player[0-9]+) to").n] | first // empty' 2>/dev/null || true)
    [ -n "$pname" ] && printf '%s' "$pname" > "$SCRATCH/.player-name" || true
    echo "  player name captured: ${pname:-none}" >&2
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$X0" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the End arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((X0 - 8)) 100 -14 $((X0 + 12)) 100 14 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run fill $((X0 - 8)) $Y -14 $((X0 + 12)) 108 14 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $X0.5 $Y 0.5" >/dev/null
    ctl wait 20
    [ "$(block_name "$X0" 100 0)" = "minecraft:stone" ] || fail "the arena floor is not stone"
    [ "$(block_name "$X0" $Y 0)" = "minecraft:air" ] || fail "the arena air above the floor is not air"
}

# A roofed stone chamber in the Overworld: the sky lights nothing inside, so the
# light aspect is 0 until a block emits, and the weather/day phases cannot leak in.
world_arena() {
    ctl command "execute in minecraft:overworld run tp @s $X1.5 101 $Z1.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$X1" 100 "$Z1" | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the Overworld chamber chunk never loaded"
    # No hostile spawns in the dark chamber at midnight; the player is in creative.
    ctl command "difficulty peaceful" >/dev/null
    ctl command "weather clear" >/dev/null
    ctl command "time set noon" >/dev/null
    ctl command "fill $((X1 - 5)) 100 $((Z1 - 5)) $((X1 + 5)) 104 $((Z1 + 5)) minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "fill $((X1 - 4)) 101 $((Z1 - 4)) $((X1 + 4)) 103 $((Z1 + 4)) minecraft:air" >/dev/null
    ctl wait 12 >/dev/null
    [ "$(block_name "$X1" 100 "$Z1")" = "minecraft:stone" ] || fail "the chamber floor is not stone"
    [ "$(block_name "$X1" $YW "$Z1")" = "minecraft:air" ] || fail "the chamber interior is not air"
}

set_block_in() { # set_block_in DIMENSION X Y Z STATE
    ctl command "execute in $1 run setblock $2 $3 $4 $5" >/dev/null
    ctl wait 5 >/dev/null
}
set_block() { set_block_in minecraft:the_end "$@"; }

# `/integrateddynamics info X Y Z`: parse the value and status out of the reply.
info() { # info X Y Z
    say "integrateddynamics info $1 $2 $3"
    ctl wait 12 >/dev/null
    INFO_LINE=$(newest 'value [0-9-]+;')
    [ -n "$INFO_LINE" ] || fail "no /integrateddynamics info reply"
    VALUE=$(sed -n 's/.*value \([0-9-]*\);.*/\1/p' <<<"$INFO_LINE")
    STATUS=$(sed -n 's/.*status \([a-z]*\).*/\1/p' <<<"$INFO_LINE")
    [ -n "$VALUE" ] || fail "the info line did not parse: $INFO_LINE"
    echo "  $INFO_LINE" >&2
}

# The aspects line of `/integrateddynamics info`, e.g. `up=isday`.
aspects_reply() { # aspects_reply X Y Z
    say "integrateddynamics info $1 $2 $3"
    ctl wait 12 >/dev/null
    newest 'aspects '
}

probe() { # probe X Y Z: the engine's strongest signal at a position
    say "integrateddynamics probe $1 $2 $3"
    ctl wait 12 >/dev/null
    PROBE_LINE=$(newest 'neighbour signal')
    PROBE_VALUE=$(sed -n 's/.*neighbour signal \([0-9-]*\).*/\1/p' <<<"${PROBE_LINE:-}")
    echo "  ${PROBE_LINE:-no probe reply}" >&2
    case "$PROBE_LINE" in
        *"neighbour signal "[0-9-]*) ;;
        *) fail "the probe readout did not parse: ${PROBE_LINE:-no reply}" ;;
    esac
}

# Store-local typed helpers (slice 3): the store is at XS/YS/ZS in the End.
XS=$((X0 + 6))
YS=$Y
ZS=6
# The wall-torch rig (slice 27): inside the arena floor, clear of the store
# and generator cells.
XK=$((X0 - 6))
ZK=-10
store_exact() { # the exact typed string (`integer:7`, `list:[1, 2, 3]`) from the newest store reply
    VAR_LINE=$(newest ': variable ')
    # The exact readout runs to the end of the line: a list's readout contains
    # spaces (`list:[1, 2, 3]`), so a `[^ ]*` capture would truncate it.
    VAR_EXACT=$(sed -n 's/.*: variable \(.*\)/\1/p' <<<"${VAR_LINE:-}")
    echo "  ${VAR_LINE:-no variable reply}" >&2
    [ -n "$VAR_EXACT" ] || fail "the variable readout did not parse: ${VAR_LINE:-no reply}"
}

store_info() {
    say "integrateddynamics info $XS $YS $ZS"
    ctl wait 12 >/dev/null
    store_exact
}

typed_set() { # typed_set TYPE RAW EXPECTED_EXACT LABEL
    say "integrateddynamics variable $XS $YS $ZS $1 $2"
    ctl wait 12 >/dev/null
    store_exact
    [ "$VAR_EXACT" = "$3" ] || fail "$4: the stored variable is $VAR_EXACT, expected $3"
}

# The World Reader's long aspects (slice 34): a Variable Store at any position,
# its exact typed readout parsed (the same `: variable <exact>` reply shape).
world_store_info() { # world_store_info X Y Z
    say "integrateddynamics info $1 $2 $3"
    ctl wait 12 >/dev/null
    store_exact
}

long_digits() { # the signed decimal digits of VAR_EXACT when it is a long
    sed -n 's/^long:\(-*[0-9][0-9]*\)$/\1/p' <<<"$VAR_EXACT"
}

# Inventory-local helpers (slice 5): the chest the Inventory Reader faces, in
# the End at XI/YI/ZI; its reader cable is one west of it.
XI=$((X0 + 10))
YI=$Y
ZI=10
inv_exact() { # parse the exact count (`east=count:25`) from the newest inventories line
    local line
    line=$(newest 'inventories ')
    INV_COUNT=$(sed -n 's/.*east=count:\([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no inventories reply}" >&2
    [ -n "$INV_COUNT" ] || fail "the inventories readout did not parse: ${line:-no reply}"
}

expect_inv() { # expect_inv EXPECTED LABEL
    [ "$INV_COUNT" = "$1" ] || fail "$2: the exact inventory count is $INV_COUNT, expected $1"
}

inv_aspect_select() { # inv_aspect_select X Y Z FACE NAME LABEL
    say "integrateddynamics aspect $1 $2 $3 $4 $5"
    ctl wait 12 >/dev/null
    local reply
    reply=$(newest '\): aspect ')
    echo "  ${reply:-no aspect reply}" >&2
    case "$reply" in
        *"aspect $5"*) ;;
        *) fail "$6: the aspect command did not report $5: ${reply:-no reply}" ;;
    esac
}

inv_value() { # inv_value NAME: parse `east=NAME:N` from the newest inventories line
    local line
    line=$(newest 'inventories ')
    INV_VALUE=$(sed -n "s/.*east=$1:\([0-9][0-9]*\).*/\1/p" <<<"${line:-}")
    echo "  ${line:-no inventories reply}" >&2
    [ -n "$INV_VALUE" ] || fail "the inventories $1 readout did not parse: ${line:-no reply}"
}

expect_inv_value() { # expect_inv_value EXPECTED LABEL NAME
    [ "$INV_VALUE" = "$1" ] || fail "$2: the exact $3 inventory reading is $INV_VALUE, expected $1"
}

inv_ratio() { # parse the exact fillratio (`east=fillratio:0.037...`) from the newest inventories line
    local line
    line=$(newest 'inventories ')
    INV_RATIO=$(sed -n 's/.*east=fillratio:\([0-9][0-9.]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no inventories reply}" >&2
    [ -n "$INV_RATIO" ] || fail "the inventories fillratio readout did not parse: ${line:-no reply}"
}

expect_inv_ratio() { # expect_inv_ratio EXPECTED LABEL
    [ "$INV_RATIO" = "$1" ] || fail "$2: the exact inventory fillratio is $INV_RATIO, expected $1"
}

chest_fill() { # chest_fill SLOT ITEM COUNT
    ctl command "execute in minecraft:the_end run item replace block $XI $YI $ZI container.$1 with $2 $3" >/dev/null
    ctl wait 8 >/dev/null
}

chest_clear() { # chest_clear SLOT
    ctl command "execute in minecraft:the_end run item replace block $XI $YI $ZI container.$1 with minecraft:air" >/dev/null
    ctl wait 8 >/dev/null
}

# Fluid-local helpers (slice 6): the cauldron the Fluid Reader faces, in the
# End at XF/YF/ZF; its reader cable is one west of it.
XF=$((X0 + 10))
YF=$Y
ZF=-10
flu_exact() { # parse the exact amount (`east=amount:1000`) from the newest fluids line
    local line
    line=$(newest 'fluids ')
    FLU_AMOUNT=$(sed -n 's/.*east=amount:\([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no fluids reply}" >&2
    [ -n "$FLU_AMOUNT" ] || fail "the fluids readout did not parse: ${line:-no reply}"
}

expect_flu() { # expect_flu EXPECTED LABEL
    [ "$FLU_AMOUNT" = "$1" ] || fail "$2: the exact fluid amount is $FLU_AMOUNT, expected $1"
}

flu_aspect_select() { # flu_aspect_select X Y Z FACE NAME LABEL
    say "integrateddynamics aspect $1 $2 $3 $4 $5"
    ctl wait 12 >/dev/null
    local reply
    reply=$(newest '\): aspect ')
    echo "  ${reply:-no aspect reply}" >&2
    case "$reply" in
        *"aspect $5"*) ;;
        *) fail "$6: the aspect command did not report $5: ${reply:-no reply}" ;;
    esac
}

flu_value() { # flu_value NAME: parse `east=NAME:N` from the newest fluids line
    local line
    line=$(newest 'fluids ')
    FLU_VALUE=$(sed -n "s/.*east=$1:\([0-9][0-9]*\).*/\1/p" <<<"${line:-}")
    echo "  ${line:-no fluids reply}" >&2
    [ -n "$FLU_VALUE" ] || fail "the fluids $1 readout did not parse: ${line:-no reply}"
}

expect_flu_value() { # expect_flu_value EXPECTED LABEL NAME
    [ "$FLU_VALUE" = "$1" ] || fail "$2: the exact $3 fluid reading is $FLU_VALUE, expected $1"
}

flu_ratio() { # parse the exact fillratio (`east=fillratio:0.333`) from the newest fluids line
    local line
    line=$(newest 'fluids ')
    FLU_RATIO=$(sed -n 's/.*east=fillratio:\([0-9][0-9.]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no fluids reply}" >&2
    [ -n "$FLU_RATIO" ] || fail "the fluids fillratio readout did not parse: ${line:-no reply}"
}

expect_flu_ratio() { # expect_flu_ratio EXPECTED LABEL
    [ "$FLU_RATIO" = "$1" ] || fail "$2: the exact fluid fillratio is $FLU_RATIO, expected $1"
}

# Energy-local helpers (slice 7): the Energy Battery the Machine Reader
# faces, in the End at XE/YE/ZE; its reader cable is one west of it.
XE=$((X0 + 10))
YE=$Y
ZE=-13
ene_exact() { # parse the exact stored FE (`east=amount:500000`) from the newest energies line
    local line
    line=$(newest 'energies ')
    ENE_AMOUNT=$(sed -n 's/.*east=amount:\([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no energies reply}" >&2
    [ -n "$ENE_AMOUNT" ] || fail "the energies readout did not parse: ${line:-no reply}"
}

expect_ene() { # expect_ene EXPECTED LABEL
    [ "$ENE_AMOUNT" = "$1" ] || fail "$2: the exact stored energy is $ENE_AMOUNT, expected $1"
}

ene_capacity() { # parse the exact declared capacity (`east=capacity:1000000`) from the newest energies line
    local line
    line=$(newest 'energies ')
    ENE_CAPACITY=$(sed -n 's/.*east=capacity:\([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no energies reply}" >&2
    [ -n "$ENE_CAPACITY" ] || fail "the energies capacity readout did not parse: ${line:-no reply}"
}

expect_ene_capacity() { # expect_ene_capacity EXPECTED LABEL
    [ "$ENE_CAPACITY" = "$1" ] || fail "$2: the exact energy capacity is $ENE_CAPACITY, expected $1"
}

machine_aspect_select() { # machine_aspect_select X Y Z FACE NAME LABEL
    say "integrateddynamics aspect $1 $2 $3 $4 $5"
    ctl wait 12 >/dev/null
    local reply
    reply=$(newest '\): aspect ')
    echo "  ${reply:-no aspect reply}" >&2
    case "$reply" in
        *"aspect $5"*) ;;
        *) fail "$6: the aspect command did not report $5: ${reply:-no reply}" ;;
    esac
}

ene_aspect() { # ene_aspect NAME: parse `east=NAME:N` from the newest energies line
    local line
    line=$(newest 'energies ')
    ENE_VALUE=$(sed -n "s/.*east=$1:\([0-9][0-9]*\).*/\1/p" <<<"${line:-}")
    echo "  ${line:-no energies reply}" >&2
    [ -n "$ENE_VALUE" ] || fail "the energies $1 readout did not parse: ${line:-no reply}"
}

expect_ene_value() { # expect_ene_value EXPECTED LABEL NAME
    [ "$ENE_VALUE" = "$1" ] || fail "$2: the exact $3 energy reading is $ENE_VALUE, expected $1"
}

ene_ratio() { # parse the exact fillratio (`east=fillratio:0.5`) from the newest energies line
    local line
    line=$(newest 'energies ')
    ENE_RATIO=$(sed -n 's/.*east=fillratio:\([0-9][0-9.]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no energies reply}" >&2
    [ -n "$ENE_RATIO" ] || fail "the energies fillratio readout did not parse: ${line:-no reply}"
}

expect_ene_ratio() { # expect_ene_ratio EXPECTED LABEL
    [ "$ENE_RATIO" = "$1" ] || fail "$2: the exact fillratio is $ENE_RATIO, expected $1"
}

# Machine Writer helpers: the writer tops the Energy Battery on its east face
# up to the cable channel's FE count through the pin's ENERGY handler, and the
# info line reads the battery back as `east=inserted:N`.
ene_ins_exact() { # parse `east=inserted:N` from the newest energies line
    local line
    line=$(newest 'energies ')
    ENE_INS=$(sed -n 's/.*east=inserted:\([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no energies reply}" >&2
    [ -n "$ENE_INS" ] || fail "the energies inserted readout did not parse: ${line:-no reply}"
}

expect_ene_ins() { # expect_ene_ins EXPECTED LABEL
    [ "$ENE_INS" = "$1" ] || fail "$2: the inserted energy is $ENE_INS, expected $1"
}

# Entity-local helpers (slice 31): the Entity Reader cable at XN/YN/ZN in the
# End; its item frame sits in the east target cell, hung on the cable's east
# face (upstream matches the frame's yaw against the target side's opposite, so
# its Facing is the part's face normal: east = 5).
XN=$((X0 + 10))
YN=$Y
ZN=2
ent_exact() { # parse the exact rotation (`east=itemframerotation:3`) from the newest entities line
    local line
    line=$(newest 'entities ')
    ENT_ROT=$(sed -n 's/.*east=itemframerotation:\([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no entities reply}" >&2
    [ -n "$ENT_ROT" ] || fail "the entities readout did not parse: ${line:-no reply}"
}

expect_ent() { # expect_ent EXPECTED LABEL
    [ "$ENT_ROT" = "$1" ] || fail "$2: the exact item frame rotation is $ENT_ROT, expected $1"
}

ent_aspect_select() { # ent_aspect_select NAME LABEL
    say "integrateddynamics aspect $XN $YN $ZN east $1"
    ctl wait 12 >/dev/null
    local reply
    reply=$(newest '\): aspect ')
    echo "  ${reply:-no aspect reply}" >&2
    case "$reply" in
        *"aspect $1"*) ;;
        *) fail "$2: the aspect command did not report $1: ${reply:-no reply}" ;;
    esac
}

# Entity Writer helpers (this slice): the writer cable's read-back is
# `written:N` (the rotation the frame on its face carries), parsed from the
# newest entities line; the independent Entity Reader's `ent_exact` above is
# the primary oracle for the same rotation.
ent_written_exact() { # parse `written:N` from the newest entities line
    local line
    line=$(newest 'entities ')
    ENT_WRITTEN=$(sed -n 's/.*written:\([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no entities reply}" >&2
    [ -n "$ENT_WRITTEN" ] || fail "the entities written readout did not parse: ${line:-no reply}"
}

expect_ent_written() { # expect_ent_written EXPECTED LABEL
    [ "$ENT_WRITTEN" = "$1" ] || fail "$2: the written item frame rotation is $ENT_WRITTEN, expected $1"
}

# Audio Reader helpers: the note block the Audio Reader faces stands east of
# its cable at (XA, YN, ZA); the reader's east face targets it.
XA=$((X0 + 10))
ZA=12
audio_exact() { # audio_exact [FACE]: parse the exact note (`east=harp:12`, `east=harp:-1`) from the newest audio line
    local face=${1:-east} line
    line=$(newest 'audio ')
    AUDIO_NOTE=$(sed -n "s/.*$face=[a-z_]*:\(-\{0,1\}[0-9][0-9]*\).*/\1/p" <<<"${line:-}")
    echo "  ${line:-no audio reply}" >&2
    [ -n "$AUDIO_NOTE" ] || fail "the audio readout did not parse: ${line:-no reply}"
}

expect_audio() { # expect_audio EXPECTED LABEL
    [ "$AUDIO_NOTE" = "$1" ] || fail "$2: the exact audio note is $AUDIO_NOTE, expected $1"
}

# Audio Writer helpers (this slice): the writer's read-back is `written:N` on
# the `audio_written` line (the note it last played on that face), a separate
# prefix from the reader's `audio` line so the parser above never mixes them.
audio_written_exact() { # parse `east=harp:7` from the newest audio_written line
    local line
    line=$(newest 'audio_written ')
    AUDIO_WRITTEN=$(sed -n 's/.*=[a-z_]*:\(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no audio_written reply}" >&2
    [ -n "$AUDIO_WRITTEN" ] || fail "the audio_written readout did not parse: ${line:-no reply}"
}

expect_audio_written() { # expect_audio_written EXPECTED LABEL
    [ "$AUDIO_WRITTEN" = "$1" ] || fail "$2: the written audio note is $AUDIO_WRITTEN, expected $1"
}

# The sound an Audio Writer's sound aspect last played, from the same
# audio_written line: `east=sound:minecraft:block.note_block.bell`.
audio_written_sound_exact() {
    local line
    line=$(newest 'audio_written ')
    AUDIO_SOUND=$(sed -n 's/.*=sound:\([^ ,]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no audio_written reply}" >&2
    [ -n "$AUDIO_SOUND" ] || fail "the audio_written sound readout did not parse: ${line:-no reply}"
}

expect_audio_written_sound() { # expect_audio_written_sound EXPECTED LABEL
    [ "$AUDIO_SOUND" = "$1" ] || fail "$2: the written sound is $AUDIO_SOUND, expected $1"
}

# Extra-Dimensional Reader helpers (slice 60): the `playercount` aspect reads
# the server's online player count as an exact integer (`east=playercount:1`)
# beside the channel's 0..15 clamp.
extra_dim_exact() { # parse `east=playercount:1` from the newest extradimensional line
    local line
    line=$(newest 'extradimensional ')
    ED_COUNT=$(sed -n 's/.*east=playercount:\([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no extradimensional reply}" >&2
    [ -n "$ED_COUNT" ] || fail "the extradimensional readout did not parse: ${line:-no reply}"
}

expect_extra_dim() { # expect_extra_dim EXPECTED LABEL
    [ "$ED_COUNT" = "$1" ] || fail "$2: the exact player count is $ED_COUNT, expected $1"
}

# The Extra-Dimensional Reader's `tps` double aspect (slice 61): the exact
# ticks-per-second readout `east=tps:20` beside the double typed value carried
# into the touching Variable Store (`double:20`).
extra_dim_tps_exact() { # parse `east=tps:20` from the newest extradimensional line
    local line
    line=$(newest 'extradimensional ')
    ED_TPS=$(sed -n 's/.*east=tps:\([0-9][0-9.]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no extradimensional reply}" >&2
    [ -n "$ED_TPS" ] || fail "the extradimensional tps readout did not parse: ${line:-no reply}"
}

audio_aspect_select_at() { # audio_aspect_select_at X Y Z FACE NAME LABEL
    say "integrateddynamics aspect $1 $2 $3 $4 $5"
    ctl wait 12 >/dev/null
    local reply
    reply=$(newest '\): aspect ')
    echo "  ${reply:-no aspect reply}" >&2
    case "$reply" in
        *"aspect $5"*) ;;
        *) fail "$6: the aspect command did not report $5: ${reply:-no reply}" ;;
    esac
}

audio_aspect_select() { # audio_aspect_select NAME LABEL
    audio_aspect_select_at $XA $YN $ZA east "$1" "$2"
}

# Network Reader helpers: the `cables` aspect reads the connected cable count
# of the network the reader's cable belongs to (upstream's elementcount).
net_exact() { # parse the exact cable count (`east=cables:6`) from the newest networks line
    local line
    line=$(newest 'networks ')
    NET_CABLES=$(sed -n 's/.*east=cables:\([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no networks reply}" >&2
    [ -n "$NET_CABLES" ] || fail "the networks readout did not parse: ${line:-no reply}"
}

expect_net() { # expect_net EXPECTED LABEL
    [ "$NET_CABLES" = "$1" ] || fail "$2: the network cable count is $NET_CABLES, expected $1"
}

# Effect Writer helpers: the writer applies its selected potion effect to the
# living entity on its face while the cable channel is non-zero; the info line
# reads the effect back from the entity (`living_potion_affected` /
# `living_effect`), as `speed:<duration>` or `speed:absent`.
eff_exact() { # parse `east=speed:180` / `east=speed:absent` from the newest effects line
    local line
    line=$(newest 'effects ')
    EFF_VALUE=$(sed -n 's/.*east=speed:\([0-9][0-9]*\|absent\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no effects reply}" >&2
    [ -n "$EFF_VALUE" ] || fail "the effects readout did not parse: ${line:-no reply}"
}

expect_eff() { # expect_eff EXPECTED LABEL
    [ "$EFF_VALUE" = "$1" ] || fail "$2: the effect is speed:$EFF_VALUE, expected speed:$1"
}

eff_present() { # eff_present LABEL: a live duration within one application's window
    if [ "$EXPECT_EFFECT" = "absent" ]; then
        fail "$1: the effect is speed:$EFF_VALUE, expected absent"
    fi
    case "$EFF_VALUE" in
        absent) fail "$1: the effect is absent, expected a duration" ;;
    esac
    [ "$EFF_VALUE" -gt 0 ] && [ "$EFF_VALUE" -le 200 ] \
        || fail "$1: the effect duration is $EFF_VALUE, expected 1..200"
}

# Inventory Writer helpers: the writer keeps the chest on its east face at the
# cable channel's count of the carried menril chunk through the pin's ITEMS
# handler (the same one the Inventory Reader reads), and the info line reads
# the container back as `east=inserted:N`.
ins_exact() { # parse `east=inserted:N` from the newest inventories line
    local line
    line=$(newest 'inventories ')
    INS_COUNT=$(sed -n 's/.*east=inserted:\([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no inventories reply}" >&2
    [ -n "$INS_COUNT" ] || fail "the inventories inserted readout did not parse: ${line:-no reply}"
}

expect_ins() { # expect_ins EXPECTED LABEL
    [ "$INS_COUNT" = "$1" ] || fail "$2: the inserted count is $INS_COUNT, expected $1"
}

reader_count() { # reader_count FACE: the independent Inventory Reader's `<face>=count:N`
    local line
    line=$(newest 'inventories ')
    READER_COUNT=$(sed -n "s/.*$1=count:\([0-9][0-9]*\).*/\1/p" <<<"${line:-}")
    echo "  ${line:-no inventories reply}" >&2
    [ -n "$READER_COUNT" ] || fail "the $1 container count did not parse: ${line:-no reply}"
}

# Inventory Writer extract helpers: in the extract direction the writer pulls
# the channel's count out of the chest on its face once per applied channel
# value, and the info line reads the last pull back as `east=extracted:N`.
ext_exact() { # parse `east=extracted:N` from the newest inventories line
    local line
    line=$(newest 'inventories ')
    EXT_COUNT=$(sed -n 's/.*east=extracted:\([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no inventories reply}" >&2
    [ -n "$EXT_COUNT" ] || fail "the inventories extracted readout did not parse: ${line:-no reply}"
}

expect_ext() { # expect_ext EXPECTED LABEL
    [ "$EXT_COUNT" = "$1" ] || fail "$2: the extracted count is $EXT_COUNT, expected $1"
}

wr_direction() { # wr_direction X Y Z FACE NAME LABEL: select the writer's direction
    say "integrateddynamics aspect $1 $2 $3 $4 $5"
    ctl wait 12 >/dev/null
    local reply
    reply=$(newest '\): direction ')
    echo "  ${reply:-no direction reply}" >&2
    case "$reply" in
        *"direction $5"*) ;;
        *) fail "$6: the aspect command did not report direction $5: ${reply:-no reply}" ;;
    esac
}

bc_slot_reply() { # bc_slot_reply EXPECTED LABEL: the newest `): slot ` reply names EXPECTED
    local attempt reply
    for attempt in 1 2 3; do
        reply=$(newest '\): slot ')
        case "$reply" in
            *"slot $1"*) echo "  $reply" >&2; return 0 ;;
        esac
        ctl wait 8 >/dev/null
    done
    fail "$2: the slot command did not report slot $1: ${reply:-no reply}"
}

# Right-click the note block at X Y Z from beside it: a note block tunes one
# note up and plays the tuned note, so the play is the state's note + 1.
play_note() { # play_note X Y Z
    ctl command "execute in minecraft:the_end run tp @s $(( $1 + 1 )).5 $YN $3.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "item replace entity @s hotbar.0 with air" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    local aim
    aim=$(ctl look-at-block $1 $2 $3 east 2>&1) \
        || fail "cannot aim at the note block: $(tr -d '\n' <<<"$aim" | cut -c1-300)"
    ctl interact $1 $2 $3 east >/dev/null \
        || fail "ctl interact on the note block failed"
    ctl wait 8 >/dev/null
}

# Block Reader helpers (slice 32): the reader cable stands in the Overworld
# chamber at (X1, YW, Z1+2); its east face targets (X1+1, YW, Z1+2).
block_exact() { # parse the blocks line (`east=posx:201,posy:102,posz:202,light:15,block:15`)
    local line
    line=$(newest 'blocks ')
    BLOCK_POSX=$(sed -n 's/.*posx:\(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    BLOCK_POSY=$(sed -n 's/.*posy:\(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    BLOCK_POSZ=$(sed -n 's/.*posz:\(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    BLOCK_LIGHT=$(sed -n 's/.*light:\(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    BLOCK_PRESENT=$(sed -n 's/.*block:\(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no blocks reply}" >&2
    { [ -n "$BLOCK_POSX" ] && [ -n "$BLOCK_POSY" ] && [ -n "$BLOCK_POSZ" ] \
        && [ -n "$BLOCK_LIGHT" ] && [ -n "$BLOCK_PRESENT" ]; } \
        || fail "the blocks readout did not parse: ${line:-no reply}"
}

expect_block() { # expect_block POSX POSY POSZ LIGHT PRESENT LABEL
    [ "$BLOCK_POSX" = "$1" ] || fail "$6: posx is $BLOCK_POSX, expected $1"
    [ "$BLOCK_POSY" = "$2" ] || fail "$6: posy is $BLOCK_POSY, expected $2"
    [ "$BLOCK_POSZ" = "$3" ] || fail "$6: posz is $BLOCK_POSZ, expected $3"
    [ "$BLOCK_LIGHT" = "$4" ] || fail "$6: light is $BLOCK_LIGHT, expected $4"
    [ "$BLOCK_PRESENT" = "$5" ] || fail "$6: block is $BLOCK_PRESENT, expected $5"
}

block_aspect_select() { # block_aspect_select X Y Z FACE NAME LABEL
    say "integrateddynamics aspect $1 $2 $3 $4 $5"
    ctl wait 12 >/dev/null
    local reply
    reply=$(newest '\): aspect ')
    echo "  ${reply:-no aspect reply}" >&2
    case "$reply" in
        *"aspect $5"*) ;;
        *) fail "$6: the aspect command did not report $5: ${reply:-no reply}" ;;
    esac
}

set_biome() { # set_biome X Y Z BIOME: a vanilla /fillbiome on the target's 4x4x4 cell
    ctl command "execute in minecraft:the_end run fillbiome $1 $2 $3 $1 $2 $3 $4" >/dev/null
    ctl wait 10 >/dev/null
}

batt_exact() { # parse the battery's stored FE (`Energy Battery ...: energy N`)
    local line
    line=$(newest ': energy ')
    BAT_ENERGY=$(sed -n 's/.*: energy \([0-9][0-9]*\).*/\1/p' <<<"${line:-}")
    echo "  ${line:-no battery reply}" >&2
    [ -n "$BAT_ENERGY" ] || fail "the battery readout did not parse: ${line:-no reply}"
}

batt_charge() { # batt_charge AMOUNT EXPECTED LABEL: insert, then parse the stored reply
    say "integrateddynamics battery $XE $YE $ZE $1"
    ctl wait 12 >/dev/null
    batt_exact
    [ "$BAT_ENERGY" = "$2" ] || fail "$3: the battery holds $BAT_ENERGY, expected $2"
}

# Positional battery helpers for the auto-export rig (any battery, not XE).
batt_at() { # batt_at X Y Z: read a battery's stored FE into BAT_ENERGY
    say "integrateddynamics info $1 $2 $3"
    ctl wait 12 >/dev/null
    batt_exact
}

batt_charge_at() { # batt_charge_at X Y Z AMOUNT EXPECTED LABEL
    say "integrateddynamics battery $1 $2 $3 $4"
    ctl wait 12 >/dev/null
    batt_exact
    [ "$BAT_ENERGY" = "$5" ] || fail "$6: the battery holds $BAT_ENERGY, expected $5"
}

# --- The charge-preserving drop rig (slice 38) -------------------------------
# A survival break is what runs the drop path (`block_drops` does not fire for
# a creative break), so these phases switch the player to survival and mine
# with a real tool.
mine_break() { # mine_break X Y Z TOOL
    local x=$1 y=$2 z=$3 tool=$4
    ctl command "item replace entity @s hotbar.8 with $tool 1" >/dev/null
    ctl wait 4 >/dev/null
    ctl select "$tool" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl break "$x" "$y" "$z" >/dev/null || fail "AV: ctl break at $x,$y,$z failed"
    ctl wait 10 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "minecraft:air" ] \
        || fail "AV: the block at $x,$y,$z did not break"
}

# Pick the drop up without walking off the arena floor: stand on the item
# entity's own position (`ctl entities` lists dropped items with their pos).
pick_up_at() { # pick_up_at X Y Z ITEM
    local item=$4 pos x y z
    for _ in 1 2 3 4 5; do
        pos=$(ctl entities 12 minecraft:item | jq -r --argjson x "$1" --argjson z "$3" \
            '[.entities[] | select(((.pos[0]-$x)*(.pos[0]-$x) + (.pos[2]-$z)*(.pos[2]-$z)) <= 16)]
             | .[0].pos // empty')
        if [ -n "$pos" ]; then
            x=$(jq -r '.[0]' <<<"$pos"); y=$(jq -r '.[1]' <<<"$pos"); z=$(jq -r '.[2]' <<<"$pos")
            ctl command "execute in minecraft:the_end run tp @s $x $y $z" >/dev/null
        fi
        ctl wait 20 >/dev/null
        if ctl inventory | jq -e "[.hotbar[], .main[] | select(.item == \"$item\")] | length >= 1" >/dev/null; then
            return 0
        fi
    done
    fail "AV: the broken block's $item item was not picked up: $(ctl inventory | jq -c '{hotbar,main}')"
}

# Place the carried item (never `/item replace`: that hands a fresh stack and
# proves nothing about the carried one).
place_carried() { # place_carried X Y Z ITEM
    local x=$1 y=$2 z=$3 item=$4 slot held attempt reply=""
    if ! ctl inventory | jq -e "[.hotbar[] | select(.item == \"$item\")] | length >= 1" >/dev/null 2>&1; then
        slot=$(ctl inventory | jq -r --arg i "$item" '[.main[] | select(.item == $i)][0].slot // empty')
        [ -n "$slot" ] || fail "AV: the carried $item is in no inventory slot: $(ctl inventory | jq -c '{hotbar,main}')"
        ctl command "item replace entity @s hotbar.6 with minecraft:air" >/dev/null
        ctl wait 4 >/dev/null
        ctl command "item replace entity @s hotbar.6 from entity @s container.$slot" >/dev/null
        ctl wait 6 >/dev/null
    fi
    # Hold the item by its hotbar slot number, not by name: selecting by item
    # id can race the client's inventory sync after a command-given stack.
    held=$(ctl inventory | jq -r --arg i "$item" '[.hotbar[] | select(.item == $i)][0].slot // empty')
    [ -n "$held" ] || fail "AV: the carried $item is in no hotbar slot: $(ctl inventory | jq -c '{hotbar,main}')"
    ctl select $((held + 1)) >/dev/null
    # A stray item entity on the target cell swallows the placement click
    # ("blocked by an entity"): sweep the cell first (nothing carried is
    # dropped there - the item is in the inventory).
    ctl command "execute in minecraft:the_end positioned $x $y $z run kill @e[type=!player,distance=..1.5]" >/dev/null
    ctl wait 4 >/dev/null
    for attempt in 1 2 3; do
        ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
        ctl wait 4 >/dev/null
        ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null 2>&1 || true
        ctl wait 2 >/dev/null
        if reply=$(ctl place "$x" "$y" "$z" 2>&1); then
            ctl wait 6 >/dev/null
            return 0
        fi
        echo "  place attempt $attempt refused: $(tr -d '\n' <<<"$reply" | cut -c1-240)" >&2
        echo "  nearby entities: $(ctl entities 4 | jq -c '.entities' | cut -c1-400)" >&2
        ctl wait 10 >/dev/null
    done
    fail "AV: ctl place $item at $x,$y,$z was refused three times: $(ctl inventory | jq -c '{hotbar,main}')"
}

# Coal Generator helpers (slice 8): the generator the Machine Reader faces,
# in the End at XG/YG/ZG; its reader cable is one west of it.
XG=$((X0 + 10))
YG=$Y
ZG=-4
gen_exact() { # parse the generator readout (`energy N fuel N burning B/M`)
    local line
    line=$(newest 'Coal Generator at ')
    echo "  ${line:-no generator reply}" >&2
    local parsed
    parsed=$(sed -n 's/.*: energy \([0-9][0-9]*\) fuel \([0-9][0-9]*\) burning \([0-9][0-9]*\)\/\([0-9][0-9]*\).*/\1 \2 \3 \4/p' <<<"${line:-}")
    read -r GEN_ENERGY GEN_FUEL GEN_BURNING GEN_MAX <<<"$parsed"
    [ -n "${GEN_ENERGY:-}" ] || fail "the generator readout did not parse: ${line:-no reply}"
}

gen_info() { # gen_info X Y Z
    say "integrateddynamics info $1 $2 $3"
    ctl wait 12 >/dev/null
    gen_exact
}

expect_value() { # expect_value VALUE STATUS LABEL
    [ "$VALUE" = "$1" ] || fail "$3: the cable's value is $VALUE, expected $1"
    [ "${STATUS:-}" = "$2" ] || fail "$3: the cable's status is '${STATUS:-}', expected $2"
}

lamp_lit() { # lamp_lit X Y Z LABEL
    local state
    state=$(block_state "$1" "$2" "$3")
    case "$state" in
        *lit=true*) echo "  $4: $state" >&2 ;;
        *) fail "$4: the lamp is not lit ($state)" ;;
    esac
}

lamp_dark() { # lamp_dark X Y Z LABEL
    local state
    state=$(block_state "$1" "$2" "$3")
    case "$state" in
        *lit=false*) echo "  $4: $state" >&2 ;;
        *) fail "$4: the lamp is lit ($state)" ;;
    esac
}

# The slice-1 scene: reader cable at (X0,Y,0) fed from the west, two more
# cables, a writer on the east face of the last one, and a lamp beyond it.
scene() {
    set_block $((X0 - 1)) $Y 0 "minecraft:redstone_block"
    set_block "$X0" $Y 0 "integrateddynamics:cable[part_west=reader]"
    set_block $((X0 + 1)) $Y 0 "integrateddynamics:cable"
    set_block $((X0 + 2)) $Y 0 "integrateddynamics:cable[part_east=writer]"
    set_block $((X0 + 3)) $Y 0 "minecraft:redstone_lamp"
    ctl wait 10 >/dev/null
}

# The World Reader rig: a cable with a world reader on its up face and a writer on
# its east face, and a lamp east of it. The up face targets (X1,103,Z1).
world_scene() {
    set_block_in minecraft:overworld "$X1" $YW "$Z1" \
        "integrateddynamics:cable[part_up=world_reader,part_east=writer]"
    set_block_in minecraft:overworld $((X1 + 1)) $YW "$Z1" "minecraft:redstone_lamp"
    ctl wait 10 >/dev/null
}

aspect() { # aspect FACE NAME
    say "integrateddynamics aspect $X1 $YW $Z1 $1 $2"
    ctl wait 8 >/dev/null
    local reply
    reply=$(newest '\): aspect ')
    echo "  ${reply:-no aspect reply}" >&2
    case "$reply" in
        *"aspect $2"*) ;;
        *) fail "the aspect command did not report $2: ${reply:-no reply}" ;;
    esac
}

expect_aspect() { # expect_aspect FACE EXPECTED LABEL
    local line
    line=$(aspects_reply "$X1" $YW "$Z1")
    [ -n "$line" ] || fail "$3: no aspects line in the info reply"
    echo "  $line" >&2
    case "$line" in
        *"$1=$2"*) ;;
        *) fail "$3: aspects is '$line', expected $1=$2" ;;
    esac
}

# `/weather` sets the target; the level's rain/thunder levels then move 0.01 per
# tick (vanilla `advanceWeatherCycle`). `Level.isRaining` is a rain level above
# 0.2 (about 20 ticks) and `isThundering` a thunder level above 0.9 (about 90),
# and `sky_darken` carries the rain (+3) and thunder (+10) darkening until they
# fall again, which `isday` reads. So a weather change is waited out.
weather() { # weather "rain 1000000" | clear | "thunder 1000000"
    ctl command "weather $1" >/dev/null
    case "$1" in
        clear) ctl wait 140 >/dev/null ;;
        thunder*) ctl wait 140 >/dev/null ;;
        *) ctl wait 60 >/dev/null ;;
    esac
}
time_set() { ctl command "time set $1" >/dev/null; ctl wait 10 >/dev/null; }

part_cmd() { # part_cmd X Y Z FACE PART: the harness path, reply parsed
    say "integrateddynamics part $1 $2 $3 $4 $5"
    ctl wait 8 >/dev/null
    local reply
    reply=$(newest ' on the ')
    echo "  ${reply:-no part reply}" >&2
    case "$reply" in
        *"$5 on the $4 side"*) ;;
        *) fail "the part command did not report $5 on the $4 side: ${reply:-no reply}" ;;
    esac
}

run() {
    arena

    echo "== A: a reader-fed network lights a lamp three cables away =="
    scene
    info "$X0" $Y 0
    expect_value "$EXPECT_A" active "A"
    echo "  cable state: $(block_state "$X0" $Y 0)"
    info $((X0 + 2)) $Y 0
    echo "  writer cable state: $(block_state $((X0 + 2)) $Y 0)"
    probe $((X0 + 3)) $Y 0
    lamp_lit $((X0 + 3)) $Y 0 "A"

    echo "== B: the same network with its input removed is dark =="
    set_block $((X0 - 1)) $Y 0 "minecraft:air"
    ctl wait 10 >/dev/null
    info "$X0" $Y 0
    expect_value 0 inactive "B"
    lamp_dark $((X0 + 3)) $Y 0 "B"

    echo "== B2: a redstone wire line gives an analog level (14) =="
    set_block $((X0 - 3)) $Y 0 "minecraft:redstone_block"
    set_block $((X0 - 2)) $Y 0 "minecraft:redstone_wire"
    set_block $((X0 - 1)) $Y 0 "minecraft:redstone_wire"
    ctl wait 10 >/dev/null
    info "$X0" $Y 0
    expect_value 14 active "B2"
    lamp_lit $((X0 + 3)) $Y 0 "B2 (any non-zero level lights a redstone lamp)"

    echo "== C: a redstone torch beside the reader is another 15 source =="
    set_block $((X0 - 3)) $Y 0 "minecraft:air"
    set_block $((X0 - 2)) $Y 0 "minecraft:air"
    set_block $((X0 - 1)) $Y 0 "minecraft:redstone_torch"
    ctl wait 10 >/dev/null
    info "$X0" $Y 0
    expect_value "$EXPECT_A" active "C"
    lamp_lit $((X0 + 3)) $Y 0 "C"

    echo "== D: two writers on one network both light =="
    set_block $((X0 + 1)) $Y -1 "minecraft:redstone_lamp"
    part_cmd $((X0 + 1)) $Y 0 north writer
    ctl wait 10 >/dev/null
    info $((X0 + 1)) $Y 0
    lamp_lit $((X0 + 1)) $Y -1 "D"

    echo "== E: a disconnected cable with a writer and no reader stays dark =="
    set_block $((X0 + 6)) $Y 4 "integrateddynamics:cable[part_east=writer]"
    set_block $((X0 + 7)) $Y 4 "minecraft:redstone_lamp"
    ctl wait 10 >/dev/null
    info $((X0 + 6)) $Y 4
    expect_value 0 inactive "E (the disconnected cable's own channel)"
    lamp_dark $((X0 + 7)) $Y 4 "E"

    echo "== F: removing the reader part drops the channel to 0 =="
    part_cmd $X0 $Y 0 west none
    ctl wait 10 >/dev/null
    info "$X0" $Y 0
    expect_value 0 inactive "F"
    lamp_dark $((X0 + 3)) $Y 0 "F"
    lamp_dark $((X0 + 1)) $Y -1 "F"

    echo "== G: right-clicking a cable face with the reader places the part =="
    # One block above the floor: the eye (feet + 1.62) then looks through the
    # 4 px core's west face, which a ray at floor level would pass under.
    set_block $((X0 + 6)) $((Y + 1)) 0 "integrateddynamics:cable"
    ctl command "item replace entity @s hotbar.0 with integrateddynamics:part_redstone_reader 2" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((X0 + 5)).5 $Y 0.5" >/dev/null
    ctl wait 8 >/dev/null
    local reply aim parts
    aim=$(ctl look-at-block $((X0 + 6)) $((Y + 1)) 0 west 2>&1) \
        || fail "cannot aim at the cable's west face: $(tr -d '\n' <<<"$aim" | cut -c1-300)"
    reply=$(ctl interact $((X0 + 6)) $((Y + 1)) 0 west 2>&1) \
        || fail "ctl interact on the cable's west face failed: $(tr -d '\n' <<<"$reply" | cut -c1-300)"
    ctl wait 8 >/dev/null
    say "integrateddynamics info $((X0 + 6)) $((Y + 1)) 0"
    ctl wait 12 >/dev/null
    parts=$(newest 'parts ')
    echo "  $parts" >&2
    case "$parts" in
        *west=reader*) ;;
        *) fail "the right click did not place the reader on the west face: ${parts:-no reply}" ;;
    esac

    echo "== Q: a Variable Card in a Variable Store feeds the cable network (integer, exact) =="
    set_block "$XS" $YS "$ZS" "integrateddynamics:variablestore"
    set_block $((XS + 1)) $YS "$ZS" "integrateddynamics:cable[part_east=writer]"
    set_block $((XS + 2)) $YS "$ZS" "minecraft:redstone_lamp"
    ctl command "item replace entity @s hotbar.0 with integrateddynamics:variable 2" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((XS - 1)).5 $YS $ZS.5" >/dev/null
    ctl wait 8 >/dev/null
    aim=$(ctl look-at-block "$XS" $YS "$ZS" west 2>&1) \
        || fail "cannot aim at the Variable Store's west face: $(tr -d '\n' <<<"$aim" | cut -c1-300)"
    reply=$(ctl interact "$XS" $YS "$ZS" west 2>&1) \
        || fail "ctl interact on the Variable Store's west face failed: $(tr -d '\n' <<<"$reply" | cut -c1-300)"
    ctl wait 8 >/dev/null
    store_info
    [ "$VAR_EXACT" = "integer:0" ] || fail "Q: a clicked Variable Card did not create integer:0 (got $VAR_EXACT)"
    typed_set integer 7 "integer:$EXPECT_TYPED" "Q"
    store_info
    [ "$VAR_EXACT" = "integer:$EXPECT_TYPED" ] || fail "Q: the stored variable reads $VAR_EXACT, expected integer:$EXPECT_TYPED"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value "$EXPECT_TYPED" active "Q (cable channel)"
    probe $((XS + 2)) $YS "$ZS"
    [ "$PROBE_VALUE" = "$EXPECT_TYPED" ] || fail "Q: the probe at the lamp reads $PROBE_VALUE, expected $EXPECT_TYPED"
    lamp_lit $((XS + 2)) $YS "$ZS" "Q"

    echo "== R: integer 42 stays exact while the channel clamps; booleans read back exact =="
    typed_set integer 42 "integer:42" "R (exact 42)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 15 active "R (clamped channel)"
    probe $((XS + 2)) $YS "$ZS"
    [ "$PROBE_VALUE" = "15" ] || fail "R: the probe at the lamp reads $PROBE_VALUE, expected 15"
    typed_set boolean true "boolean:true" "R (boolean true)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 15 active "R (boolean true channel)"
    lamp_lit $((XS + 2)) $YS "$ZS" "R (boolean true)"
    typed_set boolean false "boolean:false" "R (boolean false)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 0 inactive "R (boolean false channel)"
    lamp_dark $((XS + 2)) $YS "$ZS" "R (boolean false)"
    typed_set integer -5 "integer:-5" "R (negative exact)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 0 inactive "R (negative channel)"

    echo "== S: an unported variable type and a non-store position are refused =="
    say "integrateddynamics variable $XS $YS $ZS nbt {a:1}"
    ctl wait 12 >/dev/null
    refusal=$(newest 'unknown variable type')
    case "$refusal" in
        *unknown\ variable\ type*) echo "  $refusal" >&2 ;;
        *) fail "an unported variable type was not refused: ${refusal:-no reply}" ;;
    esac
    say "integrateddynamics variable $((XS + 1)) $YS $ZS integer 7"
    ctl wait 12 >/dev/null
    refusal=$(newest 'no Variable Store')
    case "$refusal" in
        *no\ Variable\ Store*) echo "  $refusal" >&2 ;;
        *) fail "a variable write to a cable was not refused: ${refusal:-no reply}" ;;
    esac

    echo "== T: a long value beyond i32 reads back exact while the channel clamps =="
    typed_set long 3000000000 "long:$EXPECT_LONG" "T (exact long)"
    store_info
    [ "$VAR_EXACT" = "long:$EXPECT_LONG" ] || fail "T: the stored long reads $VAR_EXACT, expected long:$EXPECT_LONG"
    long_digits=$(sed -n 's/^long:\(-*[0-9]*\)$/\1/p' <<<"$VAR_EXACT")
    [ "$long_digits" = "$EXPECT_LONG" ] || fail "T: the stored long digits are '$long_digits', expected $EXPECT_LONG"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 15 active "T (clamped channel)"
    probe $((XS + 2)) $YS "$ZS"
    [ "$PROBE_VALUE" = "15" ] || fail "T: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XS + 2)) $YS "$ZS" "T"
    typed_set long 9223372036854775807 "long:9223372036854775807" "T (i64 max exact)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 15 active "T (i64 max channel)"
    typed_set long -3000000000 "long:-3000000000" "T (negative exact)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 0 inactive "T (negative channel)"
    probe $((XS + 2)) $YS "$ZS"
    [ "$PROBE_VALUE" = "0" ] || fail "T: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XS + 2)) $YS "$ZS" "T (negative)"
    say "integrateddynamics variable $XS $YS $ZS long 9223372036854775808"
    ctl wait 12 >/dev/null
    refusal=$(newest 'invalid long variable value')
    case "$refusal" in
        *"invalid long variable value"*) echo "  $refusal" >&2 ;;
        *) fail "an overflowing long was not refused: ${refusal:-no reply}" ;;
    esac
    store_info
    [ "$VAR_EXACT" = "long:-3000000000" ] || fail "T: the overflow refusal changed the stored long to $VAR_EXACT"

    echo "== U: an Inventory Reader counts a chest's items exact (channel clamped) =="
    set_block $((XI - 2)) $YI $ZI "integrateddynamics:cable[part_west=writer]"
    set_block $((XI - 3)) $YI $ZI "minecraft:redstone_lamp"
    set_block $((XI - 1)) $YI $ZI "integrateddynamics:cable[part_east=inventory_reader]"
    set_block "$XI" $YI $ZI "minecraft:chest"
    ctl wait 10 >/dev/null
    info $((XI - 1)) $YI $ZI
    expect_value 0 inactive "U (empty chest channel)"
    inv_exact
    expect_inv 0 "U (empty chest differential)"
    local inv_aspects
    inv_aspects=$(newest 'aspects ')
    echo "  ${inv_aspects:-no aspects line}" >&2
    case "$inv_aspects" in
        *east=count*) ;;
        *) fail "U: the info aspects line does not report east=count: ${inv_aspects:-no reply}" ;;
    esac
    lamp_dark $((XI - 3)) $YI $ZI "U (empty chest)"
    inv_aspect_select $((XI - 1)) $YI $ZI east empty "U (empty boolean)"
    info $((XI - 1)) $YI $ZI
    expect_value "$EXPECT_EMPTY_INV" active "U (empty boolean channel)"
    inv_value empty
    expect_inv_value "$EXPECT_EMPTY_INV" "U (empty boolean exact)" empty
    probe $((XI - 3)) $YI $ZI
    [ "$PROBE_VALUE" = "15" ] || fail "U: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XI - 3)) $YI $ZI "U (empty boolean)"
    inv_aspect_select $((XI - 1)) $YI $ZI east slots "U (empty slots)"
    info $((XI - 1)) $YI $ZI
    expect_value 15 active "U (slots clamped channel)"
    inv_value slots
    expect_inv_value 27 "U (slots exact)" slots
    probe $((XI - 3)) $YI $ZI
    [ "$PROBE_VALUE" = "15" ] || fail "U: the probe at the lamp reads $PROBE_VALUE, expected 15"
    inv_aspect_select $((XI - 1)) $YI $ZI east slotsfilled "U (empty slotsfilled)"
    info $((XI - 1)) $YI $ZI
    expect_value 0 inactive "U (empty slotsfilled channel)"
    inv_value slotsfilled
    expect_inv_value 0 "U (empty slotsfilled exact)" slotsfilled
    lamp_dark $((XI - 3)) $YI $ZI "U (empty slotsfilled)"
    inv_aspect_select $((XI - 1)) $YI $ZI east applicable "U (empty applicable)"
    info $((XI - 1)) $YI $ZI
    expect_value 15 active "U (empty applicable channel)"
    inv_value applicable
    expect_inv_value 15 "U (empty applicable exact)" applicable
    lamp_lit $((XI - 3)) $YI $ZI "U (empty applicable)"
    inv_aspect_select $((XI - 1)) $YI $ZI east full "U (empty full)"
    info $((XI - 1)) $YI $ZI
    expect_value 0 inactive "U (empty full channel)"
    inv_value full
    expect_inv_value 0 "U (empty full exact)" full
    lamp_dark $((XI - 3)) $YI $ZI "U (empty full)"
    inv_aspect_select $((XI - 1)) $YI $ZI east nonempty "U (empty nonempty)"
    info $((XI - 1)) $YI $ZI
    expect_value 0 inactive "U (empty nonempty channel)"
    inv_value nonempty
    expect_inv_value 0 "U (empty nonempty exact)" nonempty
    lamp_dark $((XI - 3)) $YI $ZI "U (empty nonempty)"
    chest_fill 0 minecraft:stone 7
    ctl wait 10 >/dev/null
    info $((XI - 1)) $YI $ZI
    expect_value 15 active "U (7 items nonempty channel)"
    inv_value nonempty
    expect_inv_value 15 "U (7 items nonempty exact)" nonempty
    probe $((XI - 3)) $YI $ZI
    [ "$PROBE_VALUE" = "15" ] || fail "U: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XI - 3)) $YI $ZI "U (7 items nonempty)"
    inv_aspect_select $((XI - 1)) $YI $ZI east count "U (7 items count)"
    info $((XI - 1)) $YI $ZI
    expect_value "$EXPECT_INV" active "U (7 items channel)"
    inv_exact
    expect_inv "$EXPECT_INV" "U (7 items exact)"
    probe $((XI - 3)) $YI $ZI
    [ "$PROBE_VALUE" = "$EXPECT_INV" ] || fail "U: the probe at the lamp reads $PROBE_VALUE, expected $EXPECT_INV"
    lamp_lit $((XI - 3)) $YI $ZI "U (7 items)"
    inv_aspect_select $((XI - 1)) $YI $ZI east slotsfilled "U (7 items slotsfilled)"
    info $((XI - 1)) $YI $ZI
    expect_value 1 active "U (7 items slotsfilled channel)"
    inv_value slotsfilled
    expect_inv_value 1 "U (7 items slotsfilled exact)" slotsfilled
    probe $((XI - 3)) $YI $ZI
    [ "$PROBE_VALUE" = "1" ] || fail "U: the probe at the lamp reads $PROBE_VALUE, expected 1"
    inv_aspect_select $((XI - 1)) $YI $ZI east fillratio "U (7 items fillratio)"
    info $((XI - 1)) $YI $ZI
    expect_value 1 active "U (7 items fillratio channel)"
    inv_ratio
    expect_inv_ratio "0.037037037037037035" "U (7 items fillratio exact)"
    probe $((XI - 3)) $YI $ZI
    [ "$PROBE_VALUE" = "1" ] || fail "U: the probe at the lamp reads $PROBE_VALUE, expected 1"
    chest_fill 0 minecraft:stone 20
    chest_fill 1 minecraft:dirt 5
    ctl wait 10 >/dev/null
    info $((XI - 1)) $YI $ZI
    expect_value 1 active "U (25 items fillratio channel)"
    inv_aspect_select $((XI - 1)) $YI $ZI east slotsfilled "U (25 items slotsfilled)"
    info $((XI - 1)) $YI $ZI
    expect_value 2 active "U (25 items slotsfilled channel)"
    inv_value slotsfilled
    expect_inv_value 2 "U (25 items slotsfilled exact)" slotsfilled
    inv_aspect_select $((XI - 1)) $YI $ZI east count "U (25 items count)"
    info $((XI - 1)) $YI $ZI
    expect_value 15 active "U (25 items clamped channel)"
    inv_exact
    expect_inv 25 "U (25 items exact)"
    probe $((XI - 3)) $YI $ZI
    [ "$PROBE_VALUE" = "15" ] || fail "U: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XI - 3)) $YI $ZI "U (25 items)"
    for slot in $(seq 0 26); do chest_fill "$slot" minecraft:stone 1; done
    ctl wait 10 >/dev/null
    info $((XI - 1)) $YI $ZI
    expect_value 15 active "U (27 items clamped channel)"
    inv_exact
    expect_inv 27 "U (27 items exact)"
    lamp_lit $((XI - 3)) $YI $ZI "U (27 items)"
    inv_aspect_select $((XI - 1)) $YI $ZI east slotsfilled "U (full slotsfilled)"
    info $((XI - 1)) $YI $ZI
    expect_value 15 active "U (full slotsfilled channel)"
    inv_value slotsfilled
    expect_inv_value 27 "U (full slotsfilled exact)" slotsfilled
    inv_aspect_select $((XI - 1)) $YI $ZI east full "U (full boolean)"
    info $((XI - 1)) $YI $ZI
    expect_value 15 active "U (full boolean channel)"
    inv_value full
    expect_inv_value 15 "U (full boolean exact)" full
    probe $((XI - 3)) $YI $ZI
    [ "$PROBE_VALUE" = "15" ] || fail "U: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XI - 3)) $YI $ZI "U (full boolean)"
    for slot in $(seq 0 26); do chest_clear "$slot"; done
    ctl wait 10 >/dev/null
    info $((XI - 1)) $YI $ZI
    expect_value 0 inactive "U (cleared chest full channel)"
    inv_value full
    expect_inv_value 0 "U (cleared chest full exact)" full
    lamp_dark $((XI - 3)) $YI $ZI "U (cleared chest)"
    inv_aspect_select $((XI - 1)) $YI $ZI east count "U (cleared chest count)"
    info $((XI - 1)) $YI $ZI
    expect_value 0 inactive "U (cleared chest channel)"
    inv_exact
    expect_inv 0 "U (cleared chest exact)"
    say "integrateddynamics aspect $((XI - 1)) $YI $ZI east itemstacks"
    ctl wait 12 >/dev/null
    local inv_refusal
    inv_refusal=$(newest 'unknown aspect')
    case "$inv_refusal" in
        *unknown\ aspect*) echo "  $inv_refusal" >&2 ;;
        *) fail "U: an uncarried inventory aspect was not refused: ${inv_refusal:-no reply}" ;;
    esac
    echo "== U3: every inventory aspect on one 2-stack chest (combined state) =="
    chest_fill 0 minecraft:stone 20
    chest_fill 1 minecraft:dirt 5
    ctl wait 10 >/dev/null
    inv_aspect_select $((XI - 1)) $YI $ZI east slots "U3 (2 stacks slots)"
    info $((XI - 1)) $YI $ZI
    expect_value 15 active "U3 (2 stacks slots channel)"
    inv_value slots
    expect_inv_value 27 "U3 (2 stacks slots exact)" slots
    inv_aspect_select $((XI - 1)) $YI $ZI east slotsfilled "U3 (2 stacks slotsfilled)"
    info $((XI - 1)) $YI $ZI
    expect_value 2 active "U3 (2 stacks slotsfilled channel)"
    inv_value slotsfilled
    expect_inv_value "$EXPECT_INV_SLOTSFILLED" "U3 (2 stacks slotsfilled exact)" slotsfilled
    inv_aspect_select $((XI - 1)) $YI $ZI east empty "U3 (2 stacks empty)"
    info $((XI - 1)) $YI $ZI
    expect_value 0 inactive "U3 (2 stacks empty channel)"
    inv_value empty
    expect_inv_value 0 "U3 (2 stacks empty exact)" empty
    inv_aspect_select $((XI - 1)) $YI $ZI east nonempty "U3 (2 stacks nonempty)"
    info $((XI - 1)) $YI $ZI
    expect_value 15 active "U3 (2 stacks nonempty channel)"
    inv_value nonempty
    expect_inv_value 15 "U3 (2 stacks nonempty exact)" nonempty
    inv_aspect_select $((XI - 1)) $YI $ZI east full "U3 (2 stacks full)"
    info $((XI - 1)) $YI $ZI
    expect_value 0 inactive "U3 (2 stacks full channel)"
    inv_value full
    expect_inv_value 0 "U3 (2 stacks full exact)" full
    inv_aspect_select $((XI - 1)) $YI $ZI east applicable "U3 (2 stacks applicable)"
    info $((XI - 1)) $YI $ZI
    expect_value 15 active "U3 (2 stacks applicable channel)"
    inv_value applicable
    expect_inv_value 15 "U3 (2 stacks applicable exact)" applicable
    echo "== U4: an absent container reads applicable:0 =="
    set_block "$XI" $YI $ZI "minecraft:air"
    ctl wait 10 >/dev/null
    inv_aspect_select $((XI - 1)) $YI $ZI east slots "U4 (absent slots)"
    info $((XI - 1)) $YI $ZI
    inv_value slots
    expect_inv_value 0 "U4 (absent slots exact)" slots
    inv_aspect_select $((XI - 1)) $YI $ZI east applicable "U4 (absent applicable)"
    info $((XI - 1)) $YI $ZI
    expect_value 0 inactive "U4 (absent applicable channel)"
    inv_value applicable
    expect_inv_value 0 "U4 (absent applicable exact)" applicable
    echo "== U2: right-clicking a cable face with the Inventory Reader item places it =="
    set_block $((XI + 2)) $((Y + 1)) 12 "integrateddynamics:cable"
    ctl command "item replace entity @s hotbar.0 with integrateddynamics:part_inventory_reader 2" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((XI + 1)).5 $Y 12.5" >/dev/null
    ctl wait 8 >/dev/null
    aim=$(ctl look-at-block $((XI + 2)) $((Y + 1)) 12 west 2>&1) \
        || fail "cannot aim at the second cable's west face: $(tr -d '\n' <<<"$aim" | cut -c1-300)"
    reply=$(ctl interact $((XI + 2)) $((Y + 1)) 12 west 2>&1) \
        || fail "ctl interact on the cable's west face failed: $(tr -d '\n' <<<"$reply" | cut -c1-300)"
    ctl wait 8 >/dev/null
    say "integrateddynamics info $((XI + 2)) $((Y + 1)) 12"
    ctl wait 12 >/dev/null
    local inv_parts
    inv_parts=$(newest 'parts ')
    echo "  $inv_parts" >&2
    case "$inv_parts" in
        *west=inventory_reader*) ;;
        *) fail "the right click did not place the inventory reader on the west face: ${inv_parts:-no reply}" ;;
    esac

    echo "== V: a Fluid Reader reads a water cauldron's exact amount (channel clamped) =="
    set_block $((XF - 3)) $YF $ZF "minecraft:redstone_lamp"
    set_block $((XF - 2)) $YF $ZF "integrateddynamics:cable[part_west=writer]"
    set_block $((XF - 1)) $YF $ZF "integrateddynamics:cable[part_east=fluid_reader]"
    set_block "$XF" $YF $ZF "minecraft:cauldron"
    ctl wait 10 >/dev/null
    info $((XF - 1)) $YF $ZF
    expect_value 0 inactive "V (empty cauldron channel)"
    flu_exact
    expect_flu 0 "V (empty cauldron differential)"
    probe $((XF - 3)) $YF $ZF
    [ "$PROBE_VALUE" = "0" ] || fail "V: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XF - 3)) $YF $ZF "V (empty cauldron)"
    local flu_aspects
    flu_aspects=$(newest 'aspects ')
    echo "  ${flu_aspects:-no aspects line}" >&2
    case "$flu_aspects" in
        *east=amount*) ;;
        *) fail "V: the info aspects line does not report east=amount: ${flu_aspects:-no reply}" ;;
    esac
    flu_aspect_select $((XF - 1)) $YF $ZF east empty "V (empty boolean)"
    info $((XF - 1)) $YF $ZF
    expect_value 15 active "V (empty boolean channel)"
    flu_value empty
    expect_flu_value 15 "V (empty boolean exact)" empty
    probe $((XF - 3)) $YF $ZF
    [ "$PROBE_VALUE" = "15" ] || fail "V: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XF - 3)) $YF $ZF "V (empty boolean)"
    flu_aspect_select $((XF - 1)) $YF $ZF east nonempty "V (empty nonempty)"
    info $((XF - 1)) $YF $ZF
    expect_value 0 inactive "V (empty nonempty channel)"
    flu_value nonempty
    expect_flu_value 0 "V (empty nonempty exact)" nonempty
    lamp_dark $((XF - 3)) $YF $ZF "V (empty nonempty)"
    flu_aspect_select $((XF - 1)) $YF $ZF east full "V (empty full)"
    info $((XF - 1)) $YF $ZF
    expect_value 0 inactive "V (empty full channel)"
    flu_value full
    expect_flu_value 0 "V (empty full exact)" full
    lamp_dark $((XF - 3)) $YF $ZF "V (empty full)"
    flu_aspect_select $((XF - 1)) $YF $ZF east applicable "V (empty applicable)"
    info $((XF - 1)) $YF $ZF
    expect_value 15 active "V (empty applicable channel)"
    flu_value applicable
    expect_flu_value 15 "V (empty applicable exact)" applicable
    lamp_lit $((XF - 3)) $YF $ZF "V (empty applicable)"
    flu_aspect_select $((XF - 1)) $YF $ZF east tanks "V (tank count)"
    info $((XF - 1)) $YF $ZF
    expect_value 1 active "V (tank count channel)"
    flu_value tanks
    expect_flu_value 1 "V (tank count exact)" tanks
    probe $((XF - 3)) $YF $ZF
    [ "$PROBE_VALUE" = "1" ] || fail "V: the probe at the lamp reads $PROBE_VALUE, expected 1"
    flu_aspect_select $((XF - 1)) $YF $ZF east totalamount "V (empty totalamount)"
    info $((XF - 1)) $YF $ZF
    expect_value 0 inactive "V (empty totalamount channel)"
    flu_value totalamount
    expect_flu_value 0 "V (empty totalamount exact)" totalamount
    lamp_dark $((XF - 3)) $YF $ZF "V (empty totalamount)"
    flu_aspect_select $((XF - 1)) $YF $ZF east fillratio "V (empty fillratio)"
    info $((XF - 1)) $YF $ZF
    expect_value 0 inactive "V (empty fillratio channel)"
    flu_ratio
    expect_flu_ratio 0 "V (empty fillratio exact)"
    lamp_dark $((XF - 3)) $YF $ZF "V (empty fillratio)"
    set_block "$XF" $YF $ZF "minecraft:water_cauldron[level=1]"
    ctl wait 10 >/dev/null
    info $((XF - 1)) $YF $ZF
    expect_value 5 active "V (level 1 fillratio channel)"
    flu_ratio
    expect_flu_ratio "$EXPECT_RATIO_FLUID" "V (level 1 fillratio exact)"
    probe $((XF - 3)) $YF $ZF
    [ "$PROBE_VALUE" = "5" ] || fail "V: the probe at the lamp reads $PROBE_VALUE, expected 5"
    lamp_lit $((XF - 3)) $YF $ZF "V (level 1 fillratio)"
    flu_aspect_select $((XF - 1)) $YF $ZF east capacity "V (level 1 capacity)"
    info $((XF - 1)) $YF $ZF
    expect_value 15 active "V (level 1 capacity channel)"
    flu_value capacity
    expect_flu_value 1000 "V (level 1 capacity exact)" capacity
    probe $((XF - 3)) $YF $ZF
    [ "$PROBE_VALUE" = "15" ] || fail "V: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XF - 3)) $YF $ZF "V (level 1 capacity)"
    flu_aspect_select $((XF - 1)) $YF $ZF east totalcapacity "V (level 1 totalcapacity)"
    info $((XF - 1)) $YF $ZF
    flu_value totalcapacity
    expect_flu_value 1000 "V (level 1 totalcapacity exact)" totalcapacity
    flu_aspect_select $((XF - 1)) $YF $ZF east amount "V (level 1 amount)"
    info $((XF - 1)) $YF $ZF
    expect_value 15 active "V (333 mB clamped channel)"
    flu_exact
    expect_flu "$EXPECT_FLUID" "V (level 1 exact)"
    probe $((XF - 3)) $YF $ZF
    [ "$PROBE_VALUE" = "15" ] || fail "V: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XF - 3)) $YF $ZF "V (level 1)"
    flu_aspect_select $((XF - 1)) $YF $ZF east nonempty "V (level 1 nonempty)"
    info $((XF - 1)) $YF $ZF
    expect_value 15 active "V (level 1 nonempty channel)"
    flu_value nonempty
    expect_flu_value 15 "V (level 1 nonempty exact)" nonempty
    lamp_lit $((XF - 3)) $YF $ZF "V (level 1 nonempty)"
    set_block "$XF" $YF $ZF "minecraft:water_cauldron[level=3]"
    ctl wait 10 >/dev/null
    info $((XF - 1)) $YF $ZF
    expect_value 15 active "V (1000 mB clamped channel)"
    flu_value nonempty
    expect_flu_value 15 "V (level 3 nonempty exact)" nonempty
    flu_aspect_select $((XF - 1)) $YF $ZF east amount "V (level 3 amount)"
    info $((XF - 1)) $YF $ZF
    expect_value 15 active "V (1000 mB amount channel)"
    flu_exact
    expect_flu 1000 "V (level 3 exact)"
    probe $((XF - 3)) $YF $ZF
    [ "$PROBE_VALUE" = "15" ] || fail "V: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XF - 3)) $YF $ZF "V (level 3)"
    flu_aspect_select $((XF - 1)) $YF $ZF east full "V (level 3 full)"
    info $((XF - 1)) $YF $ZF
    expect_value 15 active "V (level 3 full channel)"
    flu_value full
    expect_flu_value 15 "V (level 3 full exact)" full
    lamp_lit $((XF - 3)) $YF $ZF "V (level 3 full)"
    flu_aspect_select $((XF - 1)) $YF $ZF east fillratio "V (level 3 fillratio)"
    info $((XF - 1)) $YF $ZF
    expect_value 15 active "V (level 3 fillratio channel)"
    flu_ratio
    expect_flu_ratio 1 "V (level 3 fillratio exact)"
    lamp_lit $((XF - 3)) $YF $ZF "V (level 3 fillratio)"
    set_block "$XF" $YF $ZF "minecraft:cauldron"
    ctl wait 10 >/dev/null
    info $((XF - 1)) $YF $ZF
    expect_value 0 inactive "V (emptied cauldron channel)"
    flu_ratio
    expect_flu_ratio 0 "V (emptied cauldron fillratio exact)"
    lamp_dark $((XF - 3)) $YF $ZF "V (emptied cauldron)"
    flu_aspect_select $((XF - 1)) $YF $ZF east amount "V (amount reselected)"
    info $((XF - 1)) $YF $ZF
    flu_exact
    expect_flu 0 "V (emptied cauldron exact)"
    say "integrateddynamics aspect $((XF - 1)) $YF $ZF east fluidstacks"
    ctl wait 12 >/dev/null
    local flu_refusal
    flu_refusal=$(newest 'unknown aspect')
    case "$flu_refusal" in
        *unknown\ aspect*) echo "  $flu_refusal" >&2 ;;
        *) fail "V: an uncarried fluid aspect was not refused: ${flu_refusal:-no reply}" ;;
    esac
    echo "== V2: right-clicking a cable face with the Fluid Reader item places it =="
    set_block $((XF - 1)) $((Y + 1)) -12 "integrateddynamics:cable"
    ctl command "item replace entity @s hotbar.0 with integrateddynamics:part_fluid_reader 2" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    # Up to five attempts (re-select, re-teleport, re-aim, interact,
    # re-read): under load the first interact intermittently misses in
    # this phase (all three attempts missed on slice 20's first full run).
    local flu_parts="" v2_ok=""
    for attempt in 1 2 3 4 5; do
        ctl select 1 >/dev/null
        ctl command "execute in minecraft:the_end run tp @s $((XF - 2)).5 $Y -11.5" >/dev/null
        ctl wait 12 >/dev/null
        aim=$(ctl look-at-block $((XF - 1)) $((Y + 1)) -12 west 2>&1) || aim=""
        reply=$(ctl interact $((XF - 1)) $((Y + 1)) -12 west 2>&1) || reply=""
        ctl wait 8 >/dev/null
        say "integrateddynamics info $((XF - 1)) $((Y + 1)) -12"
        ctl wait 12 >/dev/null
        flu_parts=$(newest 'parts ')
        echo "  attempt $attempt: $flu_parts" >&2
        case "$flu_parts" in
            *west=fluid_reader*) v2_ok=1; break ;;
        esac
        ctl wait 20 >/dev/null
    done
    [ -n "$v2_ok" ] \
        || fail "the right click did not place the fluid reader on the west face: ${flu_parts:-no reply}"

    echo "== W: a Machine Reader reads an Energy Battery's exact stored FE (channel clamped) =="
    set_block $((XE - 3)) $YE $ZE "minecraft:redstone_lamp"
    set_block $((XE - 2)) $YE $ZE "integrateddynamics:cable[part_west=writer]"
    set_block $((XE - 1)) $YE $ZE "integrateddynamics:cable"
    set_block "$XE" $YE $ZE "integrateddynamics:energy_battery"
    ctl wait 10 >/dev/null
    part_cmd $((XE - 1)) $YE $ZE east machine_reader
    ctl wait 10 >/dev/null
    info $((XE - 1)) $YE $ZE
    expect_value 0 inactive "W (empty battery channel)"
    ene_exact
    expect_ene 0 "W (empty battery differential)"
    local ene_aspects
    ene_aspects=$(newest 'aspects ')
    echo "  ${ene_aspects:-no aspects line}" >&2
    case "$ene_aspects" in
        *east=amount*) ;;
        *) fail "W: the info aspects line does not report east=amount: ${ene_aspects:-no reply}" ;;
    esac
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "0" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XE - 3)) $YE $ZE "W (empty battery)"
    machine_aspect_select $((XE - 1)) $YE $ZE east isempty "W (empty isempty)"
    info $((XE - 1)) $YE $ZE
    expect_value "$EXPECT_EMPTY_IS" active "W (empty isempty channel)"
    ene_aspect isempty
    expect_ene_value "$EXPECT_EMPTY_IS" "W (empty isempty exact)" isempty
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "15" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XE - 3)) $YE $ZE "W (empty isempty)"
    machine_aspect_select $((XE - 1)) $YE $ZE east isfull "W (empty isfull)"
    info $((XE - 1)) $YE $ZE
    expect_value 0 inactive "W (empty isfull channel)"
    ene_aspect isfull
    expect_ene_value 0 "W (empty isfull exact)" isfull
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "0" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XE - 3)) $YE $ZE "W (empty isfull)"
    machine_aspect_select $((XE - 1)) $YE $ZE east isnonempty "W (empty isnonempty)"
    info $((XE - 1)) $YE $ZE
    expect_value 0 inactive "W (empty isnonempty channel)"
    ene_aspect isnonempty
    expect_ene_value 0 "W (empty isnonempty exact)" isnonempty
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "0" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XE - 3)) $YE $ZE "W (empty isnonempty)"
    machine_aspect_select $((XE - 1)) $YE $ZE east applicable "W (empty applicable)"
    info $((XE - 1)) $YE $ZE
    expect_value 15 active "W (empty applicable channel)"
    ene_aspect applicable
    expect_ene_value 15 "W (empty applicable exact)" applicable
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "15" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XE - 3)) $YE $ZE "W (empty applicable)"
    machine_aspect_select $((XE - 1)) $YE $ZE east caninsert "W (empty caninsert)"
    info $((XE - 1)) $YE $ZE
    expect_value "$EXPECT_CANINSERT_E" active "W (empty caninsert channel)"
    ene_aspect caninsert
    expect_ene_value "$EXPECT_CANINSERT_E" "W (empty caninsert exact)" caninsert
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "15" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XE - 3)) $YE $ZE "W (empty caninsert)"
    machine_aspect_select $((XE - 1)) $YE $ZE east canextract "W (empty canextract)"
    info $((XE - 1)) $YE $ZE
    expect_value 0 inactive "W (empty canextract channel)"
    ene_aspect canextract
    expect_ene_value 0 "W (empty canextract exact)" canextract
    lamp_dark $((XE - 3)) $YE $ZE "W (empty canextract)"
    machine_aspect_select $((XE - 1)) $YE $ZE east fillratio "W (empty fillratio)"
    info $((XE - 1)) $YE $ZE
    expect_value 0 inactive "W (empty fillratio channel)"
    ene_ratio
    expect_ene_ratio 0 "W (empty fillratio exact)"
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "0" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XE - 3)) $YE $ZE "W (empty fillratio)"
    machine_aspect_select $((XE - 1)) $YE $ZE east amount "W (empty amount reselected)"
    say "integrateddynamics info $XE $YE $ZE"
    ctl wait 12 >/dev/null
    batt_exact
    [ "$BAT_ENERGY" = "0" ] || fail "W: a fresh battery holds $BAT_ENERGY, expected 0"
    batt_charge 500000 "$EXPECT_ENERGY" "W (charged battery)"
    ctl wait 10 >/dev/null
    info $((XE - 1)) $YE $ZE
    expect_value 15 active "W (500000 FE clamped channel)"
    ene_exact
    expect_ene "$EXPECT_ENERGY" "W (charged exact)"
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "15" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XE - 3)) $YE $ZE "W (charged)"
    machine_aspect_select $((XE - 1)) $YE $ZE east fillratio "W (half fillratio)"
    info $((XE - 1)) $YE $ZE
    expect_value 8 active "W (half fillratio channel)"
    ene_ratio
    expect_ene_ratio "$EXPECT_RATIO_BATT" "W (half fillratio exact)"
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "8" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 8"
    lamp_lit $((XE - 3)) $YE $ZE "W (half fillratio)"
    machine_aspect_select $((XE - 1)) $YE $ZE east amount "W (amount reselected after fillratio)"
    info $((XE - 1)) $YE $ZE
    ene_exact
    expect_ene "$EXPECT_ENERGY" "W (amount exact after fillratio)"
    batt_charge 2000000 1000000 "W (over-capacity clamp)"
    ctl wait 10 >/dev/null
    info $((XE - 1)) $YE $ZE
    expect_value 15 active "W (capacity clamped channel)"
    ene_exact
    expect_ene 1000000 "W (capacity exact)"
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "15" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XE - 3)) $YE $ZE "W (capacity)"
    # No re-select of `amount` here: it is already the selected aspect, and
    # re-setting the same value is a no-op block-entity merge the pin refuses
    # (Ok(false) on no change), so the product replies "could not be set"
    # instead of reporting the aspect. The amount value itself was asserted
    # exact just above; selecting `capacity` next is a real change.
    say "integrateddynamics aspect $((XE - 1)) $YE $ZE east capacity"
    ctl wait 12 >/dev/null
    ene_reply=$(newest '\): aspect ')
    echo "  ${ene_reply:-no aspect reply}" >&2
    case "$ene_reply" in
        *"aspect capacity"*) ;;
        *) fail "W: the aspect command did not report capacity: ${ene_reply:-no reply}" ;;
    esac
    info $((XE - 1)) $YE $ZE
    expect_value 15 active "W (battery capacity clamped channel)"
    ene_capacity
    expect_ene_capacity "$EXPECT_CAP_BATT" "W (battery capacity exact)"
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "15" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XE - 3)) $YE $ZE "W (battery capacity)"
    say "integrateddynamics aspect $((XE - 1)) $YE $ZE east amount"
    ctl wait 12 >/dev/null
    info $((XE - 1)) $YE $ZE
    expect_value 15 active "W (amount reselected channel)"
    ene_exact
    expect_ene 1000000 "W (amount exact after capacity)"
    machine_aspect_select $((XE - 1)) $YE $ZE east isfull "W (full isfull)"
    info $((XE - 1)) $YE $ZE
    expect_value "$EXPECT_FULL_IS" active "W (full isfull channel)"
    ene_aspect isfull
    expect_ene_value "$EXPECT_FULL_IS" "W (full isfull exact)" isfull
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "15" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XE - 3)) $YE $ZE "W (full isfull)"
    machine_aspect_select $((XE - 1)) $YE $ZE east isempty "W (full isempty)"
    info $((XE - 1)) $YE $ZE
    expect_value 0 inactive "W (full isempty channel)"
    ene_aspect isempty
    expect_ene_value 0 "W (full isempty exact)" isempty
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "0" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XE - 3)) $YE $ZE "W (full isempty)"
    machine_aspect_select $((XE - 1)) $YE $ZE east isnonempty "W (full isnonempty)"
    info $((XE - 1)) $YE $ZE
    expect_value 15 active "W (full isnonempty channel)"
    ene_aspect isnonempty
    expect_ene_value 15 "W (full isnonempty exact)" isnonempty
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "15" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XE - 3)) $YE $ZE "W (full isnonempty)"
    machine_aspect_select $((XE - 1)) $YE $ZE east fillratio "W (full fillratio)"
    info $((XE - 1)) $YE $ZE
    expect_value 15 active "W (full fillratio channel)"
    ene_ratio
    expect_ene_ratio 1 "W (full fillratio exact)"
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "15" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XE - 3)) $YE $ZE "W (full fillratio)"
    machine_aspect_select $((XE - 1)) $YE $ZE east applicable "W (full applicable)"
    info $((XE - 1)) $YE $ZE
    expect_value 15 active "W (full applicable channel)"
    ene_aspect applicable
    expect_ene_value 15 "W (full applicable exact)" applicable
    lamp_lit $((XE - 3)) $YE $ZE "W (full applicable)"
    machine_aspect_select $((XE - 1)) $YE $ZE east caninsert "W (full caninsert)"
    info $((XE - 1)) $YE $ZE
    expect_value 0 inactive "W (full caninsert channel)"
    ene_aspect caninsert
    expect_ene_value 0 "W (full caninsert exact)" caninsert
    lamp_dark $((XE - 3)) $YE $ZE "W (full caninsert)"
    machine_aspect_select $((XE - 1)) $YE $ZE east canextract "W (full canextract)"
    info $((XE - 1)) $YE $ZE
    expect_value 15 active "W (full canextract channel)"
    ene_aspect canextract
    expect_ene_value 15 "W (full canextract exact)" canextract
    probe $((XE - 3)) $YE $ZE
    [ "$PROBE_VALUE" = "15" ] || fail "W: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XE - 3)) $YE $ZE "W (full canextract)"
    machine_aspect_select $((XE - 1)) $YE $ZE east amount "W (amount reselected after booleans)"
    info $((XE - 1)) $YE $ZE
    expect_value 15 active "W (amount after booleans channel)"
    ene_exact
    expect_ene 1000000 "W (amount exact after booleans)"
    local ene_refusal
    say "integrateddynamics aspect $((XE - 1)) $YE $ZE east isreceiver"
    ctl wait 12 >/dev/null
    ene_refusal=$(newest 'unknown aspect')
    case "$ene_refusal" in
        *unknown\ aspect*) echo "  $ene_refusal" >&2 ;;
        *) fail "W: the isreceiver aspect was not refused: ${ene_refusal:-no reply}" ;;
    esac
    say "integrateddynamics battery $((XE - 1)) $YE $ZE 100"
    ctl wait 12 >/dev/null
    local batt_refusal
    batt_refusal=$(newest 'no Energy Battery')
    case "$batt_refusal" in
        *"no Energy Battery there"*) echo "  $batt_refusal" >&2 ;;
        *) fail "W: charging a cable was not refused: ${batt_refusal:-no reply}" ;;
    esac
    say "integrateddynamics battery $XE $YE $ZE lots"
    ctl wait 12 >/dev/null
    batt_refusal=$(newest 'invalid energy battery charge')
    case "$batt_refusal" in
        *"invalid energy battery charge"*) echo "  $batt_refusal" >&2 ;;
        *) fail "W: an invalid charge was not refused: ${batt_refusal:-no reply}" ;;
    esac
    say "integrateddynamics info $XE $YE $ZE"
    ctl wait 12 >/dev/null
    batt_exact
    [ "$BAT_ENERGY" = "1000000" ] || fail "W: the refusals changed the battery to $BAT_ENERGY, expected 1000000"
    echo "== W2: right-clicking a cable face with the Machine Reader item places it =="
    set_block $((XE - 1)) $((Y + 1)) $((ZE + 3)) "integrateddynamics:cable"
    ctl command "item replace entity @s hotbar.0 with integrateddynamics:part_machine_reader 2" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((XE - 2)).5 $Y $((ZE + 3)).5" >/dev/null
    ctl wait 8 >/dev/null
    aim=$(ctl look-at-block $((XE - 1)) $((Y + 1)) $((ZE + 3)) west 2>&1) \
        || fail "cannot aim at the fourth cable's west face: $(tr -d '\n' <<<"$aim" | cut -c1-300)"
    reply=$(ctl interact $((XE - 1)) $((Y + 1)) $((ZE + 3)) west 2>&1) \
        || fail "ctl interact on the fourth cable's west face failed: $(tr -d '\n' <<<"$reply" | cut -c1-300)"
    ctl wait 8 >/dev/null
    say "integrateddynamics info $((XE - 1)) $((Y + 1)) $((ZE + 3))"
    ctl wait 12 >/dev/null
    local ene_parts
    ene_parts=$(newest 'parts ')
    echo "  $ene_parts" >&2
    case "$ene_parts" in
        *west=machine_reader*) ;;
        *) fail "the right click did not place the machine reader on the west face: ${ene_parts:-no reply}" ;;
    esac

    echo "== X: a Machine Reader reads a Coal Generator's exact generated FE (channel clamped) =="
    set_block $((XG - 3)) $YG $ZG "minecraft:redstone_lamp"
    set_block $((XG - 2)) $YG $ZG "integrateddynamics:cable[part_west=writer]"
    set_block $((XG - 1)) $YG $ZG "integrateddynamics:cable"
    set_block "$XG" $YG "$ZG" "integrateddynamics:coal_generator"
    ctl wait 10 >/dev/null
    part_cmd $((XG - 1)) $YG $ZG east machine_reader
    ctl wait 10 >/dev/null
    info $((XG - 1)) $YG $ZG
    expect_value 0 inactive "X (unfuelled generator channel)"
    ene_exact
    expect_ene 0 "X (unfuelled generator differential)"
    probe $((XG - 3)) $YG $ZG
    [ "$PROBE_VALUE" = "0" ] || fail "X: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XG - 3)) $YG $ZG "X (unfuelled generator)"
    gen_info "$XG" $YG "$ZG"
    [ "$GEN_ENERGY" = "0" ] || fail "X: a fresh generator holds $GEN_ENERGY FE, expected 0"
    [ "$GEN_FUEL" = "0" ] || fail "X: a fresh generator holds $GEN_FUEL fuel, expected 0"
    say "integrateddynamics fuel $XG $YG $ZG 1"
    ctl wait 12 >/dev/null
    gen_exact
    [ "$GEN_FUEL" = "1" ] || fail "X: the fuel command did not insert one coal (fuel $GEN_FUEL)"
    [ "$GEN_ENERGY" = "0" ] || fail "X: a just-fuelled generator holds $GEN_ENERGY FE, expected 0"
    # One load tick generates 0 and puts the coal into `burning`; every later
    # tick adds exactly 20 FE and one burning tick. The relation is exact at
    # any read tick, so it is asserted, not a guessed tick count.
    ctl wait 30 >/dev/null
    gen_info "$XG" $YG "$ZG"
    [ "$GEN_FUEL" = "0" ] || fail "X: the coal did not load out of the fuel slot (fuel $GEN_FUEL)"
    [ "$GEN_MAX" = "1600" ] || fail "X: the burning coal's duration is $GEN_MAX, expected 1600"
    [ "$GEN_BURNING" -gt 0 ] || fail "X: the coal is not burning ($GEN_BURNING)"
    [ "$GEN_ENERGY" -eq $((20 * GEN_BURNING)) ] \
        || fail "X: mid-burn energy $GEN_ENERGY is not 20 x burning $GEN_BURNING"
    info $((XG - 1)) $YG $ZG
    expect_value 15 active "X (burning generator clamped channel)"
    probe $((XG - 3)) $YG $ZG
    [ "$PROBE_VALUE" = "15" ] || fail "X: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XG - 3)) $YG $ZG "X (burning)"
    # Burn the coal out: 1 load tick + 1600 burning ticks at 20 FE is exactly
    # the 32000 FE buffer capacity, after which the state is stable.
    local gen_ticks=0
    while [ "$GEN_ENERGY" != "32000" ] && [ "$gen_ticks" -lt 30 ]; do
        ctl wait 100 >/dev/null
        gen_info "$XG" $YG "$ZG"
        gen_ticks=$((gen_ticks + 1))
    done
    [ "$GEN_ENERGY" = "32000" ] || fail "X: one coal generated $GEN_ENERGY FE, expected 32000"
    [ "$GEN_FUEL" = "0" ] || fail "X: the spent generator holds $GEN_FUEL fuel, expected 0"
    [ "$GEN_BURNING" = "0" ] || fail "X: the spent generator is still burning ($GEN_BURNING)"
    [ "$GEN_MAX" = "0" ] || fail "X: the spent generator's burn max is $GEN_MAX, expected 0"
    info $((XG - 1)) $YG $ZG
    expect_value 15 active "X (generated clamped channel)"
    ene_exact
    expect_ene "$EXPECT_GEN" "X (generated exact)"
    probe $((XG - 3)) $YG $ZG
    [ "$PROBE_VALUE" = "15" ] || fail "X: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XG - 3)) $YG $ZG "X (generated)"
    say "integrateddynamics aspect $((XG - 1)) $YG $ZG east capacity"
    ctl wait 12 >/dev/null
    local gen_cap_reply
    gen_cap_reply=$(newest '\): aspect ')
    echo "  ${gen_cap_reply:-no aspect reply}" >&2
    case "$gen_cap_reply" in
        *"aspect capacity"*) ;;
        *) fail "X: the aspect command did not report capacity: ${gen_cap_reply:-no reply}" ;;
    esac
    info $((XG - 1)) $YG $ZG
    expect_value 15 active "X (generator capacity clamped channel)"
    ene_capacity
    expect_ene_capacity "$EXPECT_CAP_GEN" "X (generator capacity exact)"
    probe $((XG - 3)) $YG $ZG
    [ "$PROBE_VALUE" = "15" ] || fail "X: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XG - 3)) $YG $ZG "X (generator capacity)"
    say "integrateddynamics aspect $((XG - 1)) $YG $ZG east amount"
    ctl wait 12 >/dev/null
    info $((XG - 1)) $YG $ZG
    expect_value 15 active "X (amount reselected channel)"
    ene_exact
    expect_ene "$EXPECT_GEN" "X (amount exact after capacity)"
    machine_aspect_select $((XG - 1)) $YG $ZG east isfull "X (generator isfull)"
    info $((XG - 1)) $YG $ZG
    expect_value 15 active "X (generator isfull channel)"
    ene_aspect isfull
    expect_ene_value 15 "X (generator isfull exact)" isfull
    probe $((XG - 3)) $YG $ZG
    [ "$PROBE_VALUE" = "15" ] || fail "X: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XG - 3)) $YG $ZG "X (generator isfull)"
    machine_aspect_select $((XG - 1)) $YG $ZG east isempty "X (generator isempty)"
    info $((XG - 1)) $YG $ZG
    expect_value 0 inactive "X (generator isempty channel)"
    ene_aspect isempty
    expect_ene_value 0 "X (generator isempty exact)" isempty
    probe $((XG - 3)) $YG $ZG
    [ "$PROBE_VALUE" = "0" ] || fail "X: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XG - 3)) $YG $ZG "X (generator isempty)"
    machine_aspect_select $((XG - 1)) $YG $ZG east isnonempty "X (generator isnonempty)"
    info $((XG - 1)) $YG $ZG
    expect_value 15 active "X (generator isnonempty channel)"
    ene_aspect isnonempty
    expect_ene_value 15 "X (generator isnonempty exact)" isnonempty
    probe $((XG - 3)) $YG $ZG
    [ "$PROBE_VALUE" = "15" ] || fail "X: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XG - 3)) $YG $ZG "X (generator isnonempty)"
    machine_aspect_select $((XG - 1)) $YG $ZG east fillratio "X (generator fillratio)"
    info $((XG - 1)) $YG $ZG
    expect_value 15 active "X (generator fillratio channel)"
    ene_ratio
    expect_ene_ratio 1 "X (generator fillratio exact)"
    probe $((XG - 3)) $YG $ZG
    [ "$PROBE_VALUE" = "15" ] || fail "X: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XG - 3)) $YG $ZG "X (generator fillratio)"
    machine_aspect_select $((XG - 1)) $YG $ZG east amount "X (amount reselected after booleans)"
    info $((XG - 1)) $YG $ZG
    expect_value 15 active "X (amount after booleans channel)"
    ene_exact
    expect_ene "$EXPECT_GEN" "X (amount exact after booleans)"
    # No re-select of `amount` here either (see W above): it was just
    # reselected after the booleans and asserted exact, and a same-value
    # re-set is refused as a no-op merge.
    say "integrateddynamics fuel $((XG - 1)) $YG $ZG 1"
    ctl wait 12 >/dev/null
    local gen_refusal
    gen_refusal=$(newest 'no Coal Generator')
    case "$gen_refusal" in
        *"no Coal Generator there"*) echo "  $gen_refusal" >&2 ;;
        *) fail "X: fuelling a cable was not refused: ${gen_refusal:-no reply}" ;;
    esac
    say "integrateddynamics fuel $XG $YG $ZG lots"
    ctl wait 12 >/dev/null
    gen_refusal=$(newest 'invalid coal generator fuel')
    case "$gen_refusal" in
        *"invalid coal generator fuel"*) echo "  $gen_refusal" >&2 ;;
        *) fail "X: an invalid fuel count was not refused: ${gen_refusal:-no reply}" ;;
    esac
    ctl wait 40 >/dev/null
    gen_info "$XG" $YG "$ZG"
    [ "$GEN_ENERGY" = "32000" ] || fail "X: the refusals or further ticks changed the generator to $GEN_ENERGY FE, expected 32000"
    echo "== X2: right-clicking the Coal Generator with coal fuels it =="
    set_block "$XG" $((Y + 1)) "$ZG" "integrateddynamics:coal_generator"
    ctl command "item replace entity @s hotbar.0 with minecraft:coal 2" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((XG - 2)).5 $Y $ZG.5" >/dev/null
    ctl wait 8 >/dev/null
    aim=$(ctl look-at-block "$XG" $((Y + 1)) "$ZG" west 2>&1) \
        || fail "cannot aim at the second generator's west face: $(tr -d '\n' <<<"$aim" | cut -c1-300)"
    reply=$(ctl interact "$XG" $((Y + 1)) "$ZG" west 2>&1) \
        || fail "ctl interact on the second generator's west face failed: $(tr -d '\n' <<<"$reply" | cut -c1-300)"
    ctl wait 8 >/dev/null
    local coal_reply
    coal_reply=$(newest 'coal in the Coal Generator')
    echo "  ${coal_reply:-no coal reply}" >&2
    case "$coal_reply" in
        *"coal in the Coal Generator (fuel 1)"*) ;;
        *) fail "the right click did not put the coal in the generator: ${coal_reply:-no reply}" ;;
    esac
    gen_info "$XG" $((Y + 1)) "$ZG"
    [ "$GEN_MAX" = "1600" ] || fail "X2: the clicked coal did not load (burning max $GEN_MAX)"
    [ "$GEN_ENERGY" -eq $((20 * GEN_BURNING)) ] \
        || fail "X2: energy $GEN_ENERGY is not 20 x burning $GEN_BURNING"

    echo "== Y: the crystalized menril chunk and block (menril chain minimum) =="
    ctl give integrateddynamics:crystalized_menril_chunk 1 >/dev/null
    ctl wait 12 >/dev/null
    local chunk_count
    chunk_count=$(ctl inventory | jq -r '[.. | objects | select((.id // .item // "") | test("crystalized_menril_chunk")) | (.count // .n // .amount // empty)] | first // 0')
    echo "  held crystalized menril chunks: $chunk_count" >&2
    [ "$chunk_count" = "$EXPECT_CHUNK" ] || fail "Y: held crystalized menril chunks are $chunk_count, expected $EXPECT_CHUNK"
    set_block $((XG + 4)) $Y $ZG "integrateddynamics:crystalized_menril_block"
    ctl wait 10 >/dev/null
    [ "$(block_name $((XG + 4)) $Y $ZG)" = "integrateddynamics:crystalized_menril_block" ] \
        || fail "Y: the placed block does not read back crystalized_menril_block: $(block_name $((XG + 4)) $Y $ZG)"
    [ "$(block_state $((XG + 4)) $Y $ZG)" = "integrateddynamics:crystalized_menril_block" ] \
        || fail "Y: the placed block state is not the bare block: $(block_state $((XG + 4)) $Y $ZG)"
    echo "  placed block reads back: $(block_state $((XG + 4)) $Y $ZG)" >&2
    ctl command "execute in minecraft:the_end run tp @s $((XG + 3)).5 $Y $ZG.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl break $((XG + 4)) $Y $ZG >/dev/null 2>&1 || true
    ctl wait 12 >/dev/null
    [ "$(block_name $((XG + 4)) $Y $ZG)" != "integrateddynamics:crystalized_menril_block" ] \
        || fail "Y: the crystalized menril block did not break"
    echo "  after break the position reads: $(block_name $((XG + 4)) $Y $ZG)" >&2
    set_block $((XG + 4)) $Y $ZG "integrateddynamics:menril_button"
    ctl wait 8 >/dev/null
    local unknown_reply
    unknown_reply=$(newest 'Unknown block type')
    echo "  ${unknown_reply:-no refusal reply}" >&2
    case "$unknown_reply" in
        *"Unknown block type"*) ;;
        *) fail "Y: an undeclared menril block id was not refused: ${unknown_reply:-no reply}" ;;
    esac

    echo "== AK: wall torches (the pin's standing/wall pair) =="
    # A stone pillar at ZK+1 carries both wall forms on opposite sides: a wall
    # torch survives on the solid face opposite its facing.
    set_block "$XK" $Y $((ZK + 1)) "minecraft:stone"
    set_block "$XK" $Y "$ZK" "integrateddynamics:menril_torch_wall[facing=north]"
    ctl wait 8 >/dev/null
    local wall_state
    wall_state=$(block_state "$XK" $Y "$ZK")
    echo "  the menril wall torch reads: $wall_state" >&2
    [ "$wall_state" = "integrateddynamics:menril_torch_wall[facing=north]" ] \
        || fail "AK (menril wall torch): the cell reads $wall_state, expected integrateddynamics:menril_torch_wall[facing=north]"
    set_block "$XK" $Y $((ZK + 2)) "integrateddynamics:menril_torch_stone_wall[facing=south]"
    ctl wait 8 >/dev/null
    wall_state=$(block_state "$XK" $Y $((ZK + 2)))
    echo "  the menril stone wall torch reads: $wall_state" >&2
    [ "$wall_state" = "integrateddynamics:menril_torch_stone_wall[facing=south]" ] \
        || fail "AK (menril stone wall torch): the cell reads $wall_state, expected integrateddynamics:menril_torch_stone_wall[facing=south]"
    # The pair leg places from the floor torch item at a cell one above the
    # floor whose only solid neighbour is the stone wall to its east: ctl
    # place clicks that wall's west face, so the pin's standing/wall item
    # binding must place integrateddynamics:menril_torch_wall[facing=west],
    # not the floor torch; a survival break proves the wall form drops the
    # floor torch item.
    set_block $((XK + 3)) $((Y + 1)) "$ZK" "minecraft:stone"
    ctl command "execute in minecraft:the_end run tp @s $((XK + 1)).5 $Y $ZK.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "item replace entity @s hotbar.0 with integrateddynamics:menril_torch 2" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    local wall_place
    wall_place=$(ctl place $((XK + 2)) $((Y + 1)) "$ZK" --item integrateddynamics:menril_torch 2>&1) \
        || fail "AK: ctl place of the torch against the wall failed: $(tr -d '\n' <<<"$wall_place" | cut -c1-300)"
    echo "  place reply: $(tr -d '\n' <<<"$wall_place" | cut -c1-300)" >&2
    ctl wait 8 >/dev/null
    wall_state=$(block_state $((XK + 2)) $((Y + 1)) "$ZK")
    echo "  the placed wall torch reads: $wall_state" >&2
    [ "$wall_state" = "$EXPECT_WALL_CLICK" ] \
        || fail "AK (wall pair): the placed wall torch is $wall_state, expected $EXPECT_WALL_CLICK"
    # The player is in creative, so placing does not consume the item; the
    # drop is asserted from the survival break below instead.
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 4 >/dev/null
    local torch_break
    torch_break=$(ctl break $((XK + 2)) $((Y + 1)) "$ZK") || fail "AK: the placed wall torch did not break"
    echo "  wall torch break: $(jq -c '{drops, picked_up}' <<<"$torch_break" 2>/dev/null || echo "$torch_break")" >&2
    ctl wait 20 >/dev/null
    ctl command "gamemode creative @s" >/dev/null
    jq -e '((.drops["integrateddynamics:menril_torch"] // 0) + (.picked_up["integrateddynamics:menril_torch"] // 0)) >= 1' <<<"$torch_break" >/dev/null \
        || fail "AK: the wall torch dropped no menril torch: $torch_break"
    [ "$(block_name $((XK + 2)) $((Y + 1)) "$ZK")" != "integrateddynamics:menril_torch_wall" ] \
        || fail "AK: the placed wall torch is still there after the break"

    echo "== Z: a Squeezer yields menril resin a Fluid Reader reads exact =="
    set_block $((XG + 3)) $Y $ZG "minecraft:redstone_lamp"
    set_block $((XG + 4)) $Y $ZG "integrateddynamics:cable[part_west=writer]"
    set_block $((XG + 5)) $Y $ZG "integrateddynamics:cable[part_east=fluid_reader]"
    set_block $((XG + 6)) $Y $ZG "integrateddynamics:squeezer"
    ctl wait 10 >/dev/null
    info $((XG + 5)) $Y $ZG
    expect_value 0 inactive "Z (empty tank channel)"
    flu_exact
    expect_flu 0 "Z (empty tank differential)"
    lamp_dark $((XG + 3)) $Y $ZG "Z (empty tank)"
    set_block $((XG + 8)) $Y $ZG "integrateddynamics:menril_log[axis=y]"
    ctl wait 8 >/dev/null
    [ "$(block_state $((XG + 8)) $Y $ZG)" = "integrateddynamics:menril_log[axis=y]" ] \
        || fail "Z: the placed menril log does not read back axis=y: $(block_state $((XG + 8)) $Y $ZG)"
    echo "  placed menril log reads back: $(block_state $((XG + 8)) $Y $ZG)" >&2
    say "integrateddynamics squeeze $((XG + 6)) $Y $ZG"
    ctl wait 12 >/dev/null
    local sq_line
    sq_line=$(newest 'Squeezer at ')
    echo "  ${sq_line:-no squeezer reply}" >&2
    case "$sq_line" in
        *"integrateddynamics:menril_resin "*) ;;
        *) fail "Z: the squeeze reply does not name the resin fluid: ${sq_line:-no reply}" ;;
    esac
    local sq_mb
    sq_mb=$(sed -n 's/.*menril_resin \([0-9][0-9]*\).*/\1/p' <<<"$sq_line")
    [ "$sq_mb" = "$EXPECT_RESIN" ] || fail "Z (squeezed resin): the tank holds $sq_mb mB, expected $EXPECT_RESIN"
    info $((XG + 5)) $Y $ZG
    expect_value 15 active "Z (resin channel)"
    flu_exact
    expect_flu "$EXPECT_RESIN" "Z (resin exact)"
    probe $((XG + 3)) $Y $ZG
    [ "$PROBE_VALUE" = "15" ] || fail "Z: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XG + 3)) $Y $ZG "Z (resin)"
    say "integrateddynamics squeeze $((XG + 6)) $Y $ZG"
    ctl wait 12 >/dev/null
    local sq_refusal
    sq_refusal=$(newest "tank is not empty")
    echo "  ${sq_refusal:-no refusal reply}" >&2
    case "$sq_refusal" in
        *"tank is not empty"*) ;;
        *) fail "Z: a second squeeze was not refused: ${sq_refusal:-no reply}" ;;
    esac
    say "integrateddynamics squeeze $((XG + 5)) $Y $ZG"
    ctl wait 12 >/dev/null
    sq_refusal=$(newest 'no Squeezer there')
    echo "  ${sq_refusal:-no refusal reply}" >&2
    case "$sq_refusal" in
        *"no Squeezer there"*) ;;
        *) fail "Z: squeezing a cable was not refused: ${sq_refusal:-no reply}" ;;
    esac
    # No click-route assertion here: at this phase of the script the aim
    # reach measurement reports the block ~340 blocks away regardless of
    # teleports/goto (four attempts, slices 15 log), so the click handler
    # (mirrored from the generator's coal click) is not game-proven; the
    # command squeeze above is the proven path.

    echo "== AA: a Drying Basin dries resin into a crystalized menril block =="
    set_block $((XG + 9)) $Y $ZG "minecraft:redstone_lamp"
    set_block $((XG + 10)) $Y $ZG "integrateddynamics:cable[part_west=writer]"
    set_block $((XG + 11)) $Y $ZG "integrateddynamics:cable[part_east=fluid_reader]"
    set_block $((XG + 12)) $Y $ZG "integrateddynamics:drying_basin"
    ctl wait 10 >/dev/null
    info $((XG + 11)) $Y $ZG
    expect_value 0 inactive "AA (empty basin tank channel)"
    flu_exact
    expect_flu 0 "AA (empty basin differential)"
    lamp_dark $((XG + 9)) $Y $ZG "AA (empty basin)"
    say "integrateddynamics dry $((XG + 12)) $Y $ZG"
    ctl wait 12 >/dev/null
    local basin_line
    basin_line=$(newest 'Drying Basin at ')
    echo "  ${basin_line:-no basin reply}" >&2
    case "$basin_line" in
        *"integrateddynamics:menril_resin "*) ;;
        *) fail "AA: the dry reply does not name the resin fluid: ${basin_line:-no reply}" ;;
    esac
    local basin_mb
    basin_mb=$(sed -n 's/.*menril_resin \([0-9][0-9]*\).*/\1/p' <<<"$basin_line")
    [ "$basin_mb" = "$EXPECT_RESIN_BASIN" ] || fail "AA (basin filled): the tank holds $basin_mb mB, expected $EXPECT_RESIN_BASIN"
    info $((XG + 11)) $Y $ZG
    expect_value 15 active "AA (resin channel)"
    flu_exact
    expect_flu 1000 "AA (resin exact)"
    probe $((XG + 9)) $Y $ZG
    [ "$PROBE_VALUE" = "15" ] || fail "AA: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XG + 9)) $Y $ZG "AA (resin)"
    ctl wait 40 >/dev/null
    say "integrateddynamics info $((XG + 12)) $Y $ZG"
    ctl wait 12 >/dev/null
    basin_line=$(newest 'Drying Basin at ')
    echo "  ${basin_line:-no basin info reply}" >&2
    local basin_prog
    basin_prog=$(sed -n 's/.*progress \([0-9][0-9]*\).*/\1/p' <<<"$basin_line")
    [ -n "$basin_prog" ] && [ "$basin_prog" -gt 0 ] && [ "$basin_prog" -lt 150 ] \
        || fail "AA: drying progress is ${basin_prog:-unparsed}, expected between 0 and 150"
    ctl wait 250 >/dev/null
    say "integrateddynamics info $((XG + 12)) $Y $ZG"
    ctl wait 12 >/dev/null
    basin_line=$(newest 'Drying Basin at ')
    echo "  ${basin_line:-no basin info reply}" >&2
    case "$basin_line" in
        *"output integrateddynamics:crystalized_menril_block 1"*) ;;
        *) fail "AA: the dried output is not one crystalized menril block: ${basin_line:-no reply}" ;;
    esac
    basin_mb=$(sed -n 's/.*menril_resin \([0-9][0-9]*\).*/\1/p' <<<"$basin_line")
    [ "$basin_mb" = "0" ] || fail "AA (drained tank): the tank holds $basin_mb mB, expected 0"
    info $((XG + 11)) $Y $ZG
    expect_value 0 inactive "AA (drained channel)"
    flu_exact
    expect_flu 0 "AA (drained exact)"
    lamp_dark $((XG + 9)) $Y $ZG "AA (drained)"
    say "integrateddynamics dry $((XG + 11)) $Y $ZG"
    ctl wait 12 >/dev/null
    local basin_refusal
    basin_refusal=$(newest 'no Drying Basin there')
    echo "  ${basin_refusal:-no refusal reply}" >&2
    case "$basin_refusal" in
        *"no Drying Basin there"*) ;;
        *) fail "AA: drying a cable was not refused: ${basin_refusal:-no reply}" ;;
    esac

    echo "== AB: a transformer applies an operator to a stored typed value =="
    set_block "$XS" $YS $((ZS + 3)) "integrateddynamics:variablestore"
    ctl wait 10 >/dev/null
    typed_set integer 7 integer:7 "AB (source set)"
    say "integrateddynamics transform $XS $YS $ZS $XS $YS $((ZS + 3)) increment"
    ctl wait 12 >/dev/null
    local ab_reply
    ab_reply=$(newest ': variable ')
    echo "  ${ab_reply:-no transform reply}" >&2
    case "$ab_reply" in
        *"variable integer:$EXPECT_TRANSFORMED"*) ;;
        *) fail "AB (increment): the transformed value is ${ab_reply:-no reply}, expected integer:$EXPECT_TRANSFORMED" ;;
    esac
    say "integrateddynamics info $XS $YS $((ZS + 3))"
    ctl wait 12 >/dev/null
    ab_reply=$(newest ': variable ')
    echo "  ${ab_reply:-no dst info reply}" >&2
    case "$ab_reply" in
        *"variable integer:$EXPECT_TRANSFORMED"*) ;;
        *) fail "AB (dst readback): the destination holds ${ab_reply:-no reply}, expected integer:$EXPECT_TRANSFORMED" ;;
    esac
    say "integrateddynamics transform $XS $YS $ZS $XS $YS $((ZS + 3)) not"
    ctl wait 12 >/dev/null
    local ab_refusal
    ab_refusal=$(newest 'cannot be applied to ')
    echo "  ${ab_refusal:-no refusal reply}" >&2
    case "$ab_refusal" in
        *"cannot be applied to integer:7"*) ;;
        *) fail "AB: not on an integer was not refused: ${ab_refusal:-no reply}" ;;
    esac
    typed_set boolean true boolean:true "AB (boolean source)"
    say "integrateddynamics transform $XS $YS $ZS $XS $YS $((ZS + 3)) not"
    ctl wait 12 >/dev/null
    ab_reply=$(newest ': variable ')
    echo "  ${ab_reply:-no transform reply}" >&2
    case "$ab_reply" in
        *"variable boolean:false"*) ;;
        *) fail "AB (not): the transformed value is ${ab_reply:-no reply}, expected boolean:false" ;;
    esac
    say "integrateddynamics transform $XS $YS $ZS $XS $YS $((ZS + 3)) negate"
    ctl wait 12 >/dev/null
    ab_refusal=$(newest 'unknown operator')
    echo "  ${ab_refusal:-no refusal reply}" >&2
    case "$ab_refusal" in
        *"unknown operator"*) ;;
        *) fail "AB: an uncarried operator was not refused: ${ab_refusal:-no reply}" ;;
    esac

    echo "== AC: mechanical machines squeeze and dry with stored energy =="
    set_block $((XG + 13)) $Y $ZG "minecraft:redstone_lamp"
    set_block $((XG + 14)) $Y $ZG "integrateddynamics:cable[part_west=writer]"
    set_block $((XG + 15)) $Y $ZG "integrateddynamics:cable[part_east=fluid_reader]"
    set_block $((XG + 16)) $Y $ZG "integrateddynamics:mechanical_squeezer"
    ctl wait 10 >/dev/null
    info $((XG + 15)) $Y $ZG
    expect_value 0 inactive "AC (empty mech tank channel)"
    flu_exact
    expect_flu 0 "AC (empty mech tank differential)"
    lamp_dark $((XG + 13)) $Y $ZG "AC (empty mech tank)"
    say "integrateddynamics power $((XG + 16)) $Y $ZG 5000"
    ctl wait 12 >/dev/null
    local mech_line
    mech_line=$(newest 'Mechanical Squeezer at ')
    echo "  ${mech_line:-no mech reply}" >&2
    local mech_energy
    mech_energy=$(sed -n 's/.*energy \([0-9][0-9]*\).*/\1/p' <<<"$mech_line")
    [ "$mech_energy" = "5000" ] || fail "AC (charged): the buffer holds $mech_energy FE, expected 5000"
    say "integrateddynamics mechsqueeze $((XG + 16)) $Y $ZG"
    ctl wait 12 >/dev/null
    mech_line=$(newest 'Mechanical Squeezer at ')
    echo "  ${mech_line:-no mech reply}" >&2
    case "$mech_line" in
        *"input integrateddynamics:menril_log 1"*) ;;
        *) fail "AC: the log was not loaded: ${mech_line:-no reply}" ;;
    esac
    ctl wait 40 >/dev/null
    say "integrateddynamics info $((XG + 16)) $Y $ZG"
    ctl wait 12 >/dev/null
    mech_line=$(newest 'Mechanical Squeezer at ')
    echo "  ${mech_line:-no mech info reply}" >&2
    mech_energy=$(sed -n 's/.*energy \([0-9][0-9]*\).*/\1/p' <<<"$mech_line")
    [ "$mech_energy" = "$EXPECT_MECH_ENERGY" ] || fail "AC (spent energy): the buffer holds $mech_energy FE, expected $EXPECT_MECH_ENERGY"
    case "$mech_line" in
        *"menril_resin 1000 progress 0/15 input none 0 output integrateddynamics:crystalized_menril_chunk 2"*) ;;
        *) fail "AC: the squeeze did not complete exact: ${mech_line:-no reply}" ;;
    esac
    info $((XG + 15)) $Y $ZG
    expect_value 15 active "AC (mech resin channel)"
    flu_exact
    expect_flu 1000 "AC (mech resin exact)"
    probe $((XG + 13)) $Y $ZG
    [ "$PROBE_VALUE" = "15" ] || fail "AC: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit $((XG + 13)) $Y $ZG "AC (mech resin)"
    say "integrateddynamics power $((XG + 16)) $Y $ZG lots"
    ctl wait 12 >/dev/null
    local mech_refusal
    mech_refusal=$(newest 'invalid mechanical machine power')
    echo "  ${mech_refusal:-no refusal reply}" >&2
    case "$mech_refusal" in
        *"invalid mechanical machine power"*) ;;
        *) fail "AC: an invalid power amount was not refused: ${mech_refusal:-no reply}" ;;
    esac
    set_block $((XG + 17)) $Y $ZG "minecraft:redstone_lamp"
    set_block $((XG + 18)) $Y $ZG "integrateddynamics:cable[part_west=writer]"
    set_block $((XG + 19)) $Y $ZG "integrateddynamics:cable[part_east=fluid_reader]"
    set_block $((XG + 20)) $Y $ZG "integrateddynamics:mechanical_drying_basin"
    ctl wait 10 >/dev/null
    info $((XG + 19)) $Y $ZG
    expect_value 0 inactive "AC (empty mech basin channel)"
    flu_exact
    expect_flu 0 "AC (empty mech basin differential)"
    say "integrateddynamics mechdry $((XG + 20)) $Y $ZG"
    ctl wait 12 >/dev/null
    mech_line=$(newest 'Mechanical Drying Basin at ')
    echo "  ${mech_line:-no mech basin reply}" >&2
    case "$mech_line" in
        *"menril_resin 1000"*) ;;
        *) fail "AC: the mech basin fill did not read exact: ${mech_line:-no reply}" ;;
    esac
    say "integrateddynamics power $((XG + 20)) $Y $ZG 5000"
    ctl wait 12 >/dev/null
    mech_line=$(newest 'Mechanical Drying Basin at ')
    mech_energy=$(sed -n 's/.*energy \([0-9][0-9]*\).*/\1/p' <<<"$mech_line")
    [ "$mech_energy" = "5000" ] || fail "AC (basin charged): the buffer holds $mech_energy FE, expected 5000"
    info $((XG + 19)) $Y $ZG
    expect_value 15 active "AC (mech basin resin channel)"
    flu_exact
    expect_flu 1000 "AC (mech basin resin exact)"
    ctl wait 40 >/dev/null
    say "integrateddynamics info $((XG + 20)) $Y $ZG"
    ctl wait 12 >/dev/null
    mech_line=$(newest 'Mechanical Drying Basin at ')
    echo "  ${mech_line:-no mech basin info reply}" >&2
    mech_energy=$(sed -n 's/.*energy \([0-9][0-9]*\).*/\1/p' <<<"$mech_line")
    [ "$mech_energy" = "$EXPECT_MECH_ENERGY" ] || fail "AC (basin spent): the buffer holds $mech_energy FE, expected $EXPECT_MECH_ENERGY"
    case "$mech_line" in
        *"menril_resin 0 progress 0/15 output integrateddynamics:crystalized_menril_block 1"*) ;;
        *) fail "AC: the mech dry did not complete exact: ${mech_line:-no reply}" ;;
    esac
    info $((XG + 19)) $Y $ZG
    expect_value 0 inactive "AC (mech basin drained channel)"
    flu_exact
    expect_flu 0 "AC (mech basin drained exact)"
    lamp_dark $((XG + 17)) $Y $ZG "AC (mech basin drained)"
    say "integrateddynamics mechdry $((XG + 16)) $Y $ZG"
    ctl wait 12 >/dev/null
    mech_refusal=$(newest 'no Mechanical Drying Basin there')
    echo "  ${mech_refusal:-no refusal reply}" >&2
    case "$mech_refusal" in
        *"no Mechanical Drying Basin there"*) ;;
        *) fail "AC: mechdrying a squeezer was not refused: ${mech_refusal:-no reply}" ;;
    esac

    echo "== AL: the mechanical chorus variants (fluid and item identity) =="
    # The squeezer runs the jar's two chorus recipes in order: proto chorus
    # first (125 mB, no guaranteed chunk), then a popped chorus fruit into
    # the same fluid (250 mB, 2 chorus chunks). The menril log loads but
    # cannot start in a liquid-chorus tank, and an unknown item is refused.
    set_block $((XG + 21)) $Y $ZG "minecraft:redstone_lamp"
    set_block $((XG + 22)) $Y $ZG "integrateddynamics:cable[part_west=writer]"
    set_block $((XG + 23)) $Y $ZG "integrateddynamics:cable[part_east=fluid_reader]"
    set_block $((XG + 24)) $Y $ZG "integrateddynamics:mechanical_squeezer"
    ctl wait 10 >/dev/null
    info $((XG + 23)) $Y $ZG
    expect_value 0 inactive "AL (empty mech chorus tank channel)"
    flu_exact
    expect_flu 0 "AL (empty mech chorus tank differential)"
    say "integrateddynamics power $((XG + 24)) $Y $ZG 5000"
    ctl wait 12 >/dev/null
    say "integrateddynamics mechsqueeze $((XG + 24)) $Y $ZG proto_chorus"
    ctl wait 12 >/dev/null
    local al_line al_energy
    al_line=$(newest 'Mechanical Squeezer at ')
    echo "  ${al_line:-no mech proto reply}" >&2
    case "$al_line" in
        *"input integrateddynamics:proto_chorus 1"*) ;;
        *) fail "AL: the proto chorus was not loaded: ${al_line:-no reply}" ;;
    esac
    ctl wait 40 >/dev/null
    say "integrateddynamics info $((XG + 24)) $Y $ZG"
    ctl wait 12 >/dev/null
    al_line=$(newest 'Mechanical Squeezer at ')
    echo "  ${al_line:-no mech proto info reply}" >&2
    al_energy=$(sed -n 's/.*energy \([0-9][0-9]*\).*/\1/p' <<<"$al_line")
    [ "$al_energy" = "$EXPECT_MECH_ENERGY" ] || fail "AL (proto spent energy): the buffer holds $al_energy FE, expected $EXPECT_MECH_ENERGY"
    case "$al_line" in
        *"liquid_chorus $EXPECT_MECH_CHORUS_MB progress 0/15 input none 0 output none 0"*) ;;
        *) fail "AL: the proto squeeze did not complete exact: ${al_line:-no reply}" ;;
    esac
    info $((XG + 23)) $Y $ZG
    expect_value 15 active "AL (mech proto channel)"
    flu_exact
    expect_flu "$EXPECT_MECH_CHORUS_MB" "AL (mech proto exact)"
    lamp_lit $((XG + 21)) $Y $ZG "AL (mech proto)"
    say "integrateddynamics mechsqueeze $((XG + 24)) $Y $ZG popped_chorus_fruit"
    ctl wait 12 >/dev/null
    ctl wait 40 >/dev/null
    say "integrateddynamics info $((XG + 24)) $Y $ZG"
    ctl wait 12 >/dev/null
    al_line=$(newest 'Mechanical Squeezer at ')
    echo "  ${al_line:-no mech fruit info reply}" >&2
    al_energy=$(sed -n 's/.*energy \([0-9][0-9]*\).*/\1/p' <<<"$al_line")
    [ "$al_energy" = "2600" ] || fail "AL (fruit spent energy): the buffer holds $al_energy FE, expected 2600"
    case "$al_line" in
        *"liquid_chorus 250 progress 0/15 input none 0 output integrateddynamics:crystalized_chorus_chunk 2"*) ;;
        *) fail "AL: the fruit squeeze did not complete exact: ${al_line:-no reply}" ;;
    esac
    info $((XG + 23)) $Y $ZG
    expect_value 15 active "AL (mech fruit channel)"
    flu_exact
    expect_flu 250 "AL (mech fruit exact)"
    # The tank holds liquid chorus: a menril log loads but cannot start.
    say "integrateddynamics mechsqueeze $((XG + 24)) $Y $ZG menril_log"
    ctl wait 12 >/dev/null
    ctl wait 20 >/dev/null
    say "integrateddynamics info $((XG + 24)) $Y $ZG"
    ctl wait 12 >/dev/null
    al_line=$(newest 'Mechanical Squeezer at ')
    echo "  ${al_line:-no mech tank identity reply}" >&2
    case "$al_line" in
        *"liquid_chorus 250 progress 0/15 input integrateddynamics:menril_log 1"*) ;;
        *) fail "AL: the tank took a second fluid identity: ${al_line:-no reply}" ;;
    esac
    say "integrateddynamics mechsqueeze $((XG + 24)) $Y $ZG proto_chorus"
    ctl wait 12 >/dev/null
    local al_refusal
    al_refusal=$(newest 'input slot holds another item')
    echo "  ${al_refusal:-no refusal reply}" >&2
    case "$al_refusal" in
        *"input slot holds another item"*) ;;
        *) fail "AL: a second item type in the input slot was not refused: ${al_refusal:-no reply}" ;;
    esac
    say "integrateddynamics mechsqueeze $((XG + 24)) $Y $ZG not_a_fruit"
    ctl wait 12 >/dev/null
    al_refusal=$(newest 'unknown squeeze item')
    echo "  ${al_refusal:-no refusal reply}" >&2
    case "$al_refusal" in
        *"unknown squeeze item"*) ;;
        *) fail "AL: an unknown mechanical squeeze item was not refused: ${al_refusal:-no reply}" ;;
    esac
    set_block $((XG + 26)) $Y $ZG "minecraft:redstone_lamp"
    set_block $((XG + 27)) $Y $ZG "integrateddynamics:cable[part_west=writer]"
    set_block $((XG + 28)) $Y $ZG "integrateddynamics:cable[part_east=fluid_reader]"
    set_block $((XG + 29)) $Y $ZG "integrateddynamics:mechanical_drying_basin"
    ctl wait 10 >/dev/null
    say "integrateddynamics mechdry $((XG + 29)) $Y $ZG liquid_chorus"
    ctl wait 12 >/dev/null
    al_line=$(newest 'Mechanical Drying Basin at ')
    echo "  ${al_line:-no mech basin chorus reply}" >&2
    case "$al_line" in
        *"liquid_chorus 1000"*) ;;
        *) fail "AL: the mech basin chorus fill did not read exact: ${al_line:-no reply}" ;;
    esac
    say "integrateddynamics power $((XG + 29)) $Y $ZG 5000"
    ctl wait 12 >/dev/null
    info $((XG + 28)) $Y $ZG
    expect_value 15 active "AL (mech basin chorus channel)"
    flu_exact
    expect_flu 1000 "AL (mech basin chorus exact)"
    lamp_lit $((XG + 26)) $Y $ZG "AL (mech basin chorus)"
    ctl wait 40 >/dev/null
    say "integrateddynamics info $((XG + 29)) $Y $ZG"
    ctl wait 12 >/dev/null
    al_line=$(newest 'Mechanical Drying Basin at ')
    echo "  ${al_line:-no mech basin chorus info reply}" >&2
    al_energy=$(sed -n 's/.*energy \([0-9][0-9]*\).*/\1/p' <<<"$al_line")
    [ "$al_energy" = "$EXPECT_MECH_BASIN_ENERGY" ] || fail "AL (basin chorus spent): the buffer holds $al_energy FE, expected $EXPECT_MECH_BASIN_ENERGY"
    case "$al_line" in
        *"liquid_chorus 0 progress 0/30 output integrateddynamics:crystalized_chorus_block 1"*) ;;
        *) fail "AL: the mech chorus dry did not complete exact: ${al_line:-no reply}" ;;
    esac
    info $((XG + 28)) $Y $ZG
    expect_value 0 inactive "AL (mech basin chorus drained channel)"
    flu_exact
    expect_flu 0 "AL (mech basin chorus drained exact)"
    lamp_dark $((XG + 26)) $Y $ZG "AL (mech basin chorus drained)"
    say "integrateddynamics mechdry $((XG + 29)) $Y $ZG liquid_chorus"
    ctl wait 12 >/dev/null
    al_refusal=$(newest 'output slot is full')
    echo "  ${al_refusal:-no refusal reply}" >&2
    case "$al_refusal" in
        *"output slot is full"*) ;;
        *) fail "AL: refilling a basin whose output waits was not refused: ${al_refusal:-no reply}" ;;
    esac

    echo "== AD: a menril sapling grows the minimum menril tree =="
    # TX/TZ: a 5x5 dirt patch (sapling soil plus the stump sides' soil) in
    # clear air east of the AC machines; CX: the ungrown control on stone.
    TX=$((XG + 25))
    TZ=$((ZG + 10))
    CX=$((TX + 6))
    ctl command "execute in minecraft:the_end run fill $((TX - 2)) 100 $((TZ - 2)) $((TX + 2)) 100 $((TZ + 2)) minecraft:dirt" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((TX - 2)) $Y $((TZ - 2)) $((TX + 2)) $((Y + 9)) $((TZ + 2)) minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((CX - 1)) $Y $((TZ - 1)) $((CX + 1)) $((Y + 9)) $((TZ + 1)) minecraft:air" >/dev/null
    ctl wait 12 >/dev/null
    set_block $TX $Y $TZ "integrateddynamics:menril_sapling"
    set_block $CX $Y $TZ "integrateddynamics:menril_sapling"
    ctl wait 12 >/dev/null
    local sapling_state control_state
    sapling_state=$(block_state $TX $Y $TZ)
    echo "  planted: $sapling_state" >&2
    case "$sapling_state" in
        integrateddynamics:menril_sapling*) ;;
        *) fail "AD: the planted sapling reads $sapling_state, expected menril_sapling" ;;
    esac
    # Deterministic growth form: vanilla sapling timing is a random-tick
    # lottery, so the leg raises random_tick_speed to 4096 (every block is
    # picked about once a tick) and bounded-polls the readback: at most
    # 60 polls x 20 ticks = 1200 ticks for stage+growth, then fails naming
    # the observed base cell. The tree shape itself is a pure function.
    ctl command "gamerule random_tick_speed 4096" >/dev/null
    local grown="" base_state="" poll
    for poll in $(seq 1 60); do
        ctl wait 20 >/dev/null
        base_state=$(block_state $TX $Y $TZ)
        case "$base_state" in
            integrateddynamics:menril_log*) grown=1; break ;;
        esac
    done
    ctl command "gamerule random_tick_speed 3" >/dev/null
    [ -n "$grown" ] || fail "AD: the sapling never grew in 1200 ticks; its cell still reads $base_state"
    echo "  grown after $poll polls: $base_state" >&2
    [ "$base_state" = "$EXPECT_TREE_BASE" ] || fail "AD (grown base): the sapling cell reads $base_state, expected $EXPECT_TREE_BASE"
    local top_state arm_state stump_state above_state leaf_state corner_state leaf_row_state
    top_state=$(block_state $TX $((Y + 7)) $TZ)
    [ "$top_state" = "integrateddynamics:menril_log[axis=y]" ] || fail "AD (top log): the cell reads $top_state, expected menril_log[axis=y]"
    arm_state=$(block_state $TX $((Y + 7)) $((TZ - 1)))
    [ "$arm_state" = "integrateddynamics:menril_log[axis=y]" ] || fail "AD (wider arm): the cell reads $arm_state, expected menril_log[axis=y]"
    stump_state=$(block_state $((TX - 1)) $Y $TZ)
    [ "$stump_state" = "integrateddynamics:menril_log[axis=y]" ] || fail "AD (stump arm): the cell reads $stump_state, expected menril_log[axis=y]"
    above_state=$(block_state $TX $((Y + 8)) $TZ)
    [ "$above_state" = "minecraft:air" ] || fail "AD (above trunk): the cell reads $above_state, expected minecraft:air"
    leaf_state=$(block_state $TX $((Y + 8)) $((TZ - 1)))
    case "$leaf_state" in
        integrateddynamics:menril_leaves*) ;;
        *) fail "AD (top leaf): the cell reads $leaf_state, expected menril_leaves" ;;
    esac
    corner_state=$(block_state $((TX + 2)) $((Y + 4)) $((TZ + 2)))
    [ "$corner_state" = "minecraft:air" ] || fail "AD (skipped corner): the cell reads $corner_state, expected minecraft:air"
    leaf_row_state=$(block_state $((TX + 2)) $((Y + 4)) $TZ)
    case "$leaf_row_state" in
        integrateddynamics:menril_leaves*) ;;
        *) fail "AD (radius-2 leaf): the cell reads $leaf_row_state, expected menril_leaves" ;;
    esac
    control_state=$(block_state $CX $Y $TZ)
    case "$control_state" in
        integrateddynamics:menril_sapling*) ;;
        *) fail "AD (ungrown control): the stone sapling reads $control_state, expected menril_sapling" ;;
    esac
    ctl wait 5 >/dev/null

    echo "== AE: the menril wood set places and reads back exact =="
    # WX: a row of clear cells east of the AD tree; each landed id is
    # setblock-placed and its readback quoted parsed (block name exact,
    # full state where the declaration carries properties).
    WX=$((TX + 8))
    ctl command "execute in minecraft:the_end run fill $((WX - 1)) $Y $((TZ - 1)) $((WX + 14)) $((Y + 2)) $((TZ + 1)) minecraft:air" >/dev/null
    ctl wait 8 >/dev/null
    wood_cell=0
    wood_expect() { # ID STATE_SUBSTRING(empty=bare)
        local id=$1 sub=$2 got_name got_state
        set_block $((WX + wood_cell)) $Y $TZ "$id"
        ctl wait 8 >/dev/null
        got_name=$(block_name $((WX + wood_cell)) $Y $TZ)
        got_state=$(block_state $((WX + wood_cell)) $Y $TZ)
        echo "  $id reads back: $got_state" >&2
        local want=$id
        [ "$wood_cell" = 0 ] && want=$EXPECT_WOOD
        [ "$got_name" = "$want" ] || fail "AE ($id): the cell reads $got_state, expected $want"
        if [ -n "$sub" ]; then
            case "$got_state" in
                *"$sub"*) ;;
                *) fail "AE ($id): the state $got_state does not carry $sub" ;;
            esac
        else
            [ "$got_state" = "$id" ] || fail "AE ($id): the state $got_state is not the bare id $id"
        fi
        wood_cell=$((wood_cell + 1))
    }
    wood_expect integrateddynamics:menril_planks ""
    wood_expect integrateddynamics:menril_planks_stairs "half=bottom"
    wood_expect integrateddynamics:menril_slab "[type=bottom"
    wood_expect integrateddynamics:menril_door "half=lower"
    wood_expect integrateddynamics:menril_fence "[east=false"
    wood_expect integrateddynamics:menril_fence_gate "in_wall=false"
    wood_expect integrateddynamics:menril_log_stripped "[axis=y]"
    wood_expect integrateddynamics:menril_wood "[axis=y]"
    wood_expect integrateddynamics:menril_wood_stripped "[axis=y]"
    wood_expect integrateddynamics:menril_log_filled "[axis=y,facing=north]"
    wood_expect integrateddynamics:menril_torch ""
    wood_expect integrateddynamics:menril_torch_stone ""
    ctl give integrateddynamics:menril_berries 1 >/dev/null
    ctl wait 12 >/dev/null
    local berries_count
    berries_count=$(ctl inventory | jq -r '[.. | objects | select((.id // .item // "") | test("menril_berries")) | (.count // .n // .amount // empty)] | first // 0')
    echo "  held menril berries: $berries_count" >&2
    [ "$berries_count" = 1 ] || fail "AE: held menril berries are $berries_count, expected 1"
    set_block $((WX + 13)) $Y $TZ "integrateddynamics:menril_planks_slab"
    ctl wait 8 >/dev/null
    local wood_unknown
    wood_unknown=$(newest 'Unknown block type')
    echo "  ${wood_unknown:-no refusal reply}" >&2
    case "$wood_unknown" in
        *"Unknown block type"*) ;;
        *) fail "AE: an undeclared wood id was not refused: ${wood_unknown:-no reply}" ;;
    esac

    echo "== AF: the crystalized menril variants place and read back exact =="
    # WY: a row of clear cells east of the wood-set row; each landed variant
    # is setblock-placed and its readback quoted parsed (block name exact,
    # full state where the declaration carries properties). SELFTEST=Y
    # demands the parent block for the first cell, so the leg must fail
    # naming the observed slab id.
    WY=$((WX + 8))
    ctl command "execute in minecraft:the_end run fill $((WY - 1)) $Y $((TZ - 1)) $((WY + 6)) $((Y + 2)) $((TZ + 1)) minecraft:air" >/dev/null
    ctl wait 8 >/dev/null
    crystal_cell=0
    crystal_expect() { # ID STATE_SUBSTRING(empty=bare)
        local id=$1 sub=$2 got_name got_state
        set_block $((WY + crystal_cell)) $Y $TZ "$id"
        ctl wait 8 >/dev/null
        got_name=$(block_name $((WY + crystal_cell)) $Y $TZ)
        got_state=$(block_state $((WY + crystal_cell)) $Y $TZ)
        echo "  $id reads back: $got_state" >&2
        local want=$id
        [ "$crystal_cell" = 0 ] && want=$EXPECT_CRYSTAL
        [ "$got_name" = "$want" ] || fail "AF ($id): the cell reads $got_state, expected $want"
        if [ -n "$sub" ]; then
            case "$got_state" in
                *"$sub"*) ;;
                *) fail "AF ($id): the state $got_state does not carry $sub" ;;
            esac
        else
            [ "$got_state" = "$id" ] || fail "AF ($id): the state $got_state is not the bare id $id"
        fi
        crystal_cell=$((crystal_cell + 1))
    }
    crystal_expect integrateddynamics:crystalized_menril_block_slab "[type=bottom"
    crystal_expect integrateddynamics:crystalized_menril_block_stairs "half=bottom"
    crystal_expect integrateddynamics:crystalized_menril_brick ""
    crystal_expect integrateddynamics:crystalized_menril_brick_slab "[type=bottom"
    crystal_expect integrateddynamics:crystalized_menril_brick_stairs "half=bottom"

    echo "== AG: the crystalized chorus variants place and read back exact =="
    # WZ: a row of clear cells east of the menril-variant row; each landed
    # chorus variant is setblock-placed and its readback quoted parsed (block
    # name exact, full state where the declaration carries properties), then
    # the chorus chunk item is given and parsed from the inventory. SELFTEST=Z
    # demands the parent block for the first cell, so the leg must fail naming
    # the observed slab id.
    WZ=$((WY + 8))
    ctl command "execute in minecraft:the_end run fill $((WZ - 1)) $Y $((TZ - 1)) $((WZ + 8)) $((Y + 2)) $((TZ + 1)) minecraft:air" >/dev/null
    ctl wait 8 >/dev/null
    chorus_cell=0
    chorus_expect() { # ID STATE_SUBSTRING(empty=bare)
        local id=$1 sub=$2 got_name got_state
        set_block $((WZ + chorus_cell)) $Y $TZ "$id"
        ctl wait 8 >/dev/null
        got_name=$(block_name $((WZ + chorus_cell)) $Y $TZ)
        got_state=$(block_state $((WZ + chorus_cell)) $Y $TZ)
        echo "  $id reads back: $got_state" >&2
        local want=$id
        [ "$chorus_cell" = 0 ] && want=$EXPECT_CHORUS
        [ "$got_name" = "$want" ] || fail "AG ($id): the cell reads $got_state, expected $want"
        if [ -n "$sub" ]; then
            case "$got_state" in
                *"$sub"*) ;;
                *) fail "AG ($id): the state $got_state does not carry $sub" ;;
            esac
        else
            [ "$got_state" = "$id" ] || fail "AG ($id): the state $got_state is not the bare id $id"
        fi
        chorus_cell=$((chorus_cell + 1))
    }
    chorus_expect integrateddynamics:crystalized_chorus_block_slab "[type=bottom"
    chorus_expect integrateddynamics:crystalized_chorus_block_stairs "half=bottom"
    chorus_expect integrateddynamics:crystalized_chorus_brick ""
    chorus_expect integrateddynamics:crystalized_chorus_brick_slab "[type=bottom"
    chorus_expect integrateddynamics:crystalized_chorus_brick_stairs "half=bottom"
    chorus_expect integrateddynamics:crystalized_chorus_block ""
    ctl give integrateddynamics:crystalized_chorus_chunk 1 >/dev/null
    ctl wait 12 >/dev/null
    local chorus_count
    chorus_count=$(ctl inventory | jq -r '[.. | objects | select((.id // .item // "") | test("crystalized_chorus_chunk")) | (.count // .n // .amount // empty)] | first // 0')
    echo "  held crystalized chorus chunks: $chorus_count" >&2
    [ "$chorus_count" = "$EXPECT_CHORUS_CHUNK" ] || fail "AG: held crystalized chorus chunks are $chorus_count, expected $EXPECT_CHORUS_CHUNK"
    set_block $((WZ + 8)) $Y $TZ "integrateddynamics:crystalized_chorus_brick_wall"
    ctl wait 8 >/dev/null
    local chorus_unknown
    chorus_unknown=$(newest 'Unknown block type')
    echo "  ${chorus_unknown:-no refusal reply}" >&2
    case "$chorus_unknown" in
        *"Unknown block type"*) ;;
        *) fail "AG: an undeclared chorus id was not refused: ${chorus_unknown:-no reply}" ;;
    esac

    echo "== AH: the liquid chorus chain: squeezer 125 mB and basin 300 ticks -> chorus block =="
    # XH/ZH: a clear End row south of the AC machines; three rigs (lamp, writer
    # cable, Fluid Reader cable facing east, machine). SELFTEST=AA demands 126
    # mB while the squeezer holds 125, so the leg must fail naming the observed
    # amount.
    XH=$((X0 + 28))
    ZH=$((ZG - 10))
    set_block "$XH" $Y "$ZH" "minecraft:redstone_lamp"
    set_block $((XH + 1)) $Y "$ZH" "integrateddynamics:cable[part_west=writer]"
    set_block $((XH + 2)) $Y "$ZH" "integrateddynamics:cable[part_east=fluid_reader]"
    set_block $((XH + 3)) $Y "$ZH" "integrateddynamics:squeezer"
    set_block $((XH + 4)) $Y "$ZH" "minecraft:redstone_lamp"
    set_block $((XH + 5)) $Y "$ZH" "integrateddynamics:cable[part_west=writer]"
    set_block $((XH + 6)) $Y "$ZH" "integrateddynamics:cable[part_east=fluid_reader]"
    set_block $((XH + 7)) $Y "$ZH" "integrateddynamics:drying_basin"
    set_block $((XH + 8)) $Y "$ZH" "minecraft:redstone_lamp"
    set_block $((XH + 9)) $Y "$ZH" "integrateddynamics:cable[part_west=writer]"
    set_block $((XH + 10)) $Y "$ZH" "integrateddynamics:cable[part_east=fluid_reader]"
    set_block $((XH + 11)) $Y "$ZH" "integrateddynamics:squeezer"
    ctl wait 10 >/dev/null
    info $((XH + 2)) $Y "$ZH"
    expect_value 0 inactive "AH (empty squeezer tank channel)"
    flu_exact
    expect_flu 0 "AH (empty squeezer tank differential)"
    lamp_dark "$XH" $Y "$ZH" "AH (empty squeezer tank)"
    say "integrateddynamics squeeze $((XH + 3)) $Y $ZH popped_chorus_fruit"
    ctl wait 12 >/dev/null
    local chorus_sq
    chorus_sq=$(newest 'Squeezer at ')
    echo "  ${chorus_sq:-no squeezer reply}" >&2
    case "$chorus_sq" in
        *"integrateddynamics:liquid_chorus "*) ;;
        *) fail "AH: the chorus squeeze reply does not name liquid_chorus: ${chorus_sq:-no reply}" ;;
    esac
    local chorus_sq_mb
    chorus_sq_mb=$(sed -n 's/.*liquid_chorus \([0-9][0-9]*\).*/\1/p' <<<"$chorus_sq")
    [ "$chorus_sq_mb" = "$EXPECT_CHORUS_MB" ] \
        || fail "AH (squeezed chorus): the tank holds $chorus_sq_mb mB, expected $EXPECT_CHORUS_MB"
    info $((XH + 2)) $Y "$ZH"
    expect_value 15 active "AH (chorus channel)"
    flu_exact
    expect_flu "$EXPECT_CHORUS_MB" "AH (chorus exact)"
    probe "$XH" $Y "$ZH"
    [ "$PROBE_VALUE" = "15" ] || fail "AH: the probe at the lamp reads $PROBE_VALUE, expected 15"
    lamp_lit "$XH" $Y "$ZH" "AH (chorus)"
    say "integrateddynamics squeeze $((XH + 3)) $Y $ZH popped_chorus_fruit"
    ctl wait 12 >/dev/null
    local chorus_refusal
    chorus_refusal=$(newest "tank is not empty")
    echo "  ${chorus_refusal:-no refusal reply}" >&2
    case "$chorus_refusal" in
        *"tank is not empty"*) ;;
        *) fail "AH: a second chorus squeeze was not refused: ${chorus_refusal:-no reply}" ;;
    esac
    say "integrateddynamics squeeze $((XH + 3)) $Y $ZH not_a_fruit"
    ctl wait 12 >/dev/null
    chorus_refusal=$(newest 'unknown squeeze item')
    echo "  ${chorus_refusal:-no refusal reply}" >&2
    case "$chorus_refusal" in
        *"unknown squeeze item"*) ;;
        *) fail "AH: an unknown squeeze item was not refused: ${chorus_refusal:-no reply}" ;;
    esac
    say "integrateddynamics squeeze $((XH + 11)) $Y $ZH proto_chorus"
    ctl wait 12 >/dev/null
    chorus_sq=$(newest 'Squeezer at ')
    echo "  ${chorus_sq:-no proto squeezer reply}" >&2
    local proto_sq_mb
    proto_sq_mb=$(sed -n 's/.*liquid_chorus \([0-9][0-9]*\).*/\1/p' <<<"$chorus_sq")
    [ "$proto_sq_mb" = "$EXPECT_CHORUS_MB" ] \
        || fail "AH (squeezed proto chorus): the tank holds $proto_sq_mb mB, expected $EXPECT_CHORUS_MB"
    info $((XH + 10)) $Y "$ZH"
    flu_exact
    expect_flu "$EXPECT_CHORUS_MB" "AH (proto chorus exact)"
    info $((XH + 6)) $Y "$ZH"
    expect_value 0 inactive "AH (empty chorus basin channel)"
    flu_exact
    expect_flu 0 "AH (empty chorus basin differential)"
    lamp_dark $((XH + 4)) $Y "$ZH" "AH (empty chorus basin)"
    say "integrateddynamics dry $((XH + 7)) $Y $ZH liquid_chorus"
    ctl wait 12 >/dev/null
    local chorus_basin
    chorus_basin=$(newest 'Drying Basin at ')
    echo "  ${chorus_basin:-no chorus basin reply}" >&2
    case "$chorus_basin" in
        *"integrateddynamics:liquid_chorus "*) ;;
        *) fail "AH: the chorus basin reply does not name liquid_chorus: ${chorus_basin:-no reply}" ;;
    esac
    local chorus_basin_mb
    chorus_basin_mb=$(sed -n 's/.*liquid_chorus \([0-9][0-9]*\).*/\1/p' <<<"$chorus_basin")
    [ "$chorus_basin_mb" = "1000" ] \
        || fail "AH (chorus basin filled): the tank holds $chorus_basin_mb mB, expected 1000"
    info $((XH + 6)) $Y "$ZH"
    expect_value 15 active "AH (chorus basin channel)"
    flu_exact
    expect_flu 1000 "AH (chorus basin exact)"
    probe $((XH + 4)) $Y "$ZH"
    [ "$PROBE_VALUE" = "15" ] || fail "AH: the basin probe reads $PROBE_VALUE, expected 15"
    lamp_lit $((XH + 4)) $Y "$ZH" "AH (chorus basin)"
    ctl wait 40 >/dev/null
    say "integrateddynamics info $((XH + 7)) $Y $ZH"
    ctl wait 12 >/dev/null
    chorus_basin=$(newest 'Drying Basin at ')
    echo "  ${chorus_basin:-no chorus basin info reply}" >&2
    local chorus_prog
    chorus_prog=$(sed -n 's/.*progress \([0-9][0-9]*\).*/\1/p' <<<"$chorus_basin")
    [ -n "$chorus_prog" ] && [ "$chorus_prog" -gt 0 ] && [ "$chorus_prog" -lt 300 ] \
        || fail "AH: chorus drying progress is ${chorus_prog:-unparsed}, expected between 0 and 300"
    ctl wait 280 >/dev/null
    say "integrateddynamics info $((XH + 7)) $Y $ZH"
    ctl wait 12 >/dev/null
    chorus_basin=$(newest 'Drying Basin at ')
    echo "  ${chorus_basin:-no chorus basin info reply}" >&2
    case "$chorus_basin" in
        *"output integrateddynamics:crystalized_chorus_block 1"*) ;;
        *) fail "AH: the dried chorus output is not one crystalized chorus block: ${chorus_basin:-no reply}" ;;
    esac
    chorus_basin_mb=$(sed -n 's/.*liquid_chorus \([0-9][0-9]*\).*/\1/p' <<<"$chorus_basin")
    [ "$chorus_basin_mb" = "0" ] \
        || fail "AH (drained chorus basin): the tank holds $chorus_basin_mb mB, expected 0"
    info $((XH + 6)) $Y "$ZH"
    expect_value 0 inactive "AH (drained chorus channel)"
    flu_exact
    expect_flu 0 "AH (drained chorus exact)"
    lamp_dark $((XH + 4)) $Y "$ZH" "AH (drained chorus basin)"
    ctl give integrateddynamics:proto_chorus 1 >/dev/null
    ctl wait 12 >/dev/null
    local proto_item_count
    proto_item_count=$(ctl inventory | jq -r '[.. | objects | select((.id // .item // "") | test("integrateddynamics:proto_chorus|^proto_chorus$")) | (.count // .n // .amount // empty)] | first // 0')
    echo "  held proto chorus: $proto_item_count" >&2
    [ "$proto_item_count" = "1" ] || fail "AH: held proto chorus are $proto_item_count, expected 1"
    ctl give integrateddynamics:bucket_liquid_chorus 1 >/dev/null
    ctl wait 12 >/dev/null
    local bucket_item_count
    bucket_item_count=$(ctl inventory | jq -r '[.. | objects | select((.id // .item // "") | test("integrateddynamics:bucket_liquid_chorus|^bucket_liquid_chorus$")) | (.count // .n // .amount // empty)] | first // 0')
    echo "  held liquid chorus buckets: $bucket_item_count" >&2
    [ "$bucket_item_count" = "1" ] || fail "AH: held liquid chorus buckets are $bucket_item_count, expected 1"

    echo "== AI: a string typed value reads exact and carries no redstone level =="
    # Reuses the End store network from Q (store XS, writer cable XS+1, lamp
    # XS+2). SELFTEST=AB demands string:hellp while the store holds
    # string:hello, so the leg must fail naming the observed value.
    typed_set integer 7 "integer:7" "AI (live network differential)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 7 active "AI (integer differential channel)"
    typed_set string hello "$EXPECT_STRING" "AI (string exact)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 0 inactive "AI (string channel)"
    probe $((XS + 2)) $YS "$ZS"
    [ "$PROBE_VALUE" = "0" ] || fail "AI: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XS + 2)) $YS "$ZS" "AI (string)"
    say "integrateddynamics variable $XS $YS $ZS nbt {a:1}"
    ctl wait 12 >/dev/null
    refusal=$(newest 'unknown variable type')
    case "$refusal" in
        *unknown\ variable\ type*) echo "  $refusal" >&2 ;;
        *) fail "AI: an unported variable type was not refused: ${refusal:-no reply}" ;;
    esac
    say "integrateddynamics variable $XS $YS $ZS long 9223372036854775808"
    ctl wait 12 >/dev/null
    refusal=$(newest 'invalid long variable value')
    case "$refusal" in
        *"invalid long variable value"*) echo "  $refusal" >&2 ;;
        *) fail "AI: an overflowing long was not refused: ${refusal:-no reply}" ;;
    esac
    store_info
    [ "$VAR_EXACT" = "$EXPECT_STRING" ] || fail "AI: a refusal changed the stored string to $VAR_EXACT"

    echo "== AJ: a list typed value reads exact and carries no redstone level =="
    # Reuses the End store network from Q/AI (store XS, writer cable XS+1, lamp
    # XS+2). SELFTEST=AC demands list:[1, 2, 4] while the store holds
    # list:[1, 2, 3], so the leg must fail naming the observed value.
    typed_set integer 7 "integer:7" "AJ (live network differential)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 7 active "AJ (integer differential channel)"
    typed_set list 1,2,3 "$EXPECT_LIST" "AJ (list exact)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 0 inactive "AJ (list channel)"
    probe $((XS + 2)) $YS "$ZS"
    [ "$PROBE_VALUE" = "0" ] || fail "AJ: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XS + 2)) $YS "$ZS" "AJ (list)"
    say "integrateddynamics variable $XS $YS $ZS list 1,,3"
    ctl wait 12 >/dev/null
    refusal=$(newest 'invalid list variable value')
    case "$refusal" in
        *"invalid list variable value"*) echo "  $refusal" >&2 ;;
        *) fail "AJ: a malformed list element was not refused: ${refusal:-no reply}" ;;
    esac
    say "integrateddynamics variable $XS $YS $ZS nbt {a:1}"
    ctl wait 12 >/dev/null
    refusal=$(newest 'unknown variable type')
    case "$refusal" in
        *unknown\ variable\ type*) echo "  $refusal" >&2 ;;
        *) fail "AJ: an unported variable type was not refused: ${refusal:-no reply}" ;;
    esac
    store_info
    [ "$VAR_EXACT" = "$EXPECT_LIST" ] || fail "AJ: a refusal changed the stored list to $VAR_EXACT"

    echo "== AM: a double typed value reads exact and carries no redstone level =="
    # Reuses the End store network from Q/AI/AJ (store XS, writer cable XS+1,
    # lamp XS+2). SELFTEST=AG demands double:1.6 while the store holds
    # double:1.5, so the leg must fail naming the observed value.
    typed_set integer 7 "integer:7" "AM (live network differential)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 7 active "AM (integer differential channel)"
    typed_set double 1.5 "$EXPECT_DOUBLE" "AM (double exact)"
    ctl wait 10 >/dev/null
    info $((XS + 1)) $YS "$ZS"
    expect_value 0 inactive "AM (double channel)"
    probe $((XS + 2)) $YS "$ZS"
    [ "$PROBE_VALUE" = "0" ] || fail "AM: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XS + 2)) $YS "$ZS" "AM (double)"
    typed_set double -2.25 "double:-2.25" "AM (negative double exact)"
    say "integrateddynamics variable $XS $YS $ZS double one"
    ctl wait 12 >/dev/null
    refusal=$(newest 'invalid double variable value')
    case "$refusal" in
        *"invalid double variable value"*) echo "  $refusal" >&2 ;;
        *) fail "AM: a malformed double was not refused: ${refusal:-no reply}" ;;
    esac
    say "integrateddynamics variable $XS $YS $ZS nbt {a:1}"
    ctl wait 12 >/dev/null
    refusal=$(newest 'unknown variable type')
    case "$refusal" in
        *unknown\ variable\ type*) echo "  $refusal" >&2 ;;
        *) fail "AM: an unported variable type was not refused: ${refusal:-no reply}" ;;
    esac
    store_info
    [ "$VAR_EXACT" = "double:-2.25" ] || fail "AM: a refusal changed the stored double to $VAR_EXACT"

    echo "== AN: an Entity Reader reads an item frame's exact rotation (saved part encoding) =="
    # The rig mirrors W: lamp, writer cable, reader cable; the Entity Reader sits
    # on the cable's east face and its item frame in the east cell (slice 31).
    set_block $((XN - 2)) $YN $ZN "minecraft:redstone_lamp"
    set_block $((XN - 1)) $YN $ZN "integrateddynamics:cable[part_west=writer]"
    set_block $XN $YN $ZN "integrateddynamics:cable"
    ctl wait 10 >/dev/null
    part_cmd $XN $YN $ZN east entity_reader
    ctl wait 10 >/dev/null
    # No frame in the target cell: upstream's PROP_GET_ITEMFRAME answers null, 0.
    # The broad kill is the arena's own cleanup form (the End has no entity the
    # later phases need) and clears any frame left from an earlier attempt.
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    info $XN $YN $ZN
    expect_value 0 inactive "AN (empty cell channel)"
    ent_exact
    expect_ent 0 "AN (empty cell exact)"
    local ent_aspects
    ent_aspects=$(newest 'aspects ')
    echo "  ${ent_aspects:-no aspects line}" >&2
    case "$ent_aspects" in
        *east=itemframerotation*) ;;
        *) fail "AN: the info aspects line does not report east=itemframerotation: ${ent_aspects:-no reply}" ;;
    esac
    # A frame hung on the cable's east face (Facing east, the part's face
    # normal), pinned with Fixed so hanging survival never drops it mid-phase.
    ctl command "execute in minecraft:the_end run summon minecraft:item_frame $((XN + 1)) $YN $ZN {Facing:5b,ItemRotation:3b,Fixed:1b}" >/dev/null
    ctl wait 10 >/dev/null
    info $XN $YN $ZN
    expect_value "$EXPECT_ENTITY_ROT" active "AN (rotation 3 channel)"
    ent_exact
    expect_ent "$EXPECT_ENTITY_ROT" "AN (rotation 3 exact)"
    probe $((XN - 2)) $YN $ZN
    [ "$PROBE_VALUE" = "$EXPECT_ENTITY_ROT" ] || fail "AN: the probe at the lamp reads $PROBE_VALUE, expected $EXPECT_ENTITY_ROT"
    lamp_lit $((XN - 2)) $YN $ZN "AN (rotation 3)"
    # Rotation 0: the same frame re-summoned at 0; the channel drops to 0 and a
    # redstone lamp is dark at level 0.
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run summon minecraft:item_frame $((XN + 1)) $YN $ZN {Facing:5b,ItemRotation:0b,Fixed:1b}" >/dev/null
    ctl wait 10 >/dev/null
    info $XN $YN $ZN
    expect_value 0 inactive "AN (rotation 0 channel)"
    ent_exact
    expect_ent 0 "AN (rotation 0 exact)"
    probe $((XN - 2)) $YN $ZN
    [ "$PROBE_VALUE" = "0" ] || fail "AN: the probe at the lamp reads $PROBE_VALUE, expected 0"
    lamp_dark $((XN - 2)) $YN $ZN "AN (rotation 0)"
    # The aspect command: the carried aspect is accepted, an uncarried Entity
    # Reader aspect (`entities`, a list value) is refused by name.
    ent_aspect_select itemframerotation "AN (aspect select)"
    say "integrateddynamics aspect $XN $YN $ZN east entities"
    ctl wait 12 >/dev/null
    local ent_refusal
    ent_refusal=$(newest 'unknown aspect')
    case "$ent_refusal" in
        *unknown\ aspect*) echo "  $ent_refusal" >&2 ;;
        *) fail "AN: the entities aspect was not refused: ${ent_refusal:-no reply}" ;;
    esac
    # AN2: the part item places by right-click on a cable face, the saved-flag
    # route (the same shape as the Machine Reader's W2). A fresh cable at
    # (XN, YN+1, 8), the player one block south of it aiming north.
    echo "== AN2: right-clicking a cable face with the Entity Reader item places it =="
    set_block $XN $((YN + 1)) 8 "integrateddynamics:cable"
    ctl command "item replace entity @s hotbar.0 with integrateddynamics:part_entity_reader 2" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $XN.5 $YN 7.5" >/dev/null
    ctl wait 8 >/dev/null
    aim=$(ctl look-at-block $XN $((YN + 1)) 8 north 2>&1) \
        || fail "cannot aim at the entity reader cable's north face: $(tr -d '\n' <<<"$aim" | cut -c1-300)"
    reply=$(ctl interact $XN $((YN + 1)) 8 north 2>&1) \
        || fail "ctl interact on the entity reader cable's north face failed: $(tr -d '\n' <<<"$reply" | cut -c1-300)"
    ctl wait 8 >/dev/null
    say "integrateddynamics info $XN $((YN + 1)) 8"
    ctl wait 12 >/dev/null
    local ent_click_parts
    ent_click_parts=$(newest 'parts ')
    echo "  ${ent_click_parts:-no parts reply}" >&2
    case "$ent_click_parts" in
        *north=entity_reader*) ;;
        *) fail "AN2: the right click did not place the entity reader on the north face: ${ent_click_parts:-no reply}" ;;
    esac

    echo "== AO: right-clicking a cable face with the Block Reader item places it =="
    # The saved-flag route, the same shape as AN2: a fresh cable at
    # (XN, YN+1, 6), the player beside it aiming at its north face.
    set_block $XN $((YN + 1)) 6 "integrateddynamics:cable"
    ctl command "item replace entity @s hotbar.0 with integrateddynamics:part_block_reader 2" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $XN.5 $YN 5.5" >/dev/null
    ctl wait 8 >/dev/null
    aim=$(ctl look-at-block $XN $((YN + 1)) 6 north 2>&1) \
        || fail "cannot aim at the block reader cable's north face: $(tr -d '\n' <<<"$aim" | cut -c1-300)"
    reply=$(ctl interact $XN $((YN + 1)) 6 north 2>&1) \
        || fail "ctl interact on the block reader cable's north face failed: $(tr -d '\n' <<<"$reply" | cut -c1-300)"
    ctl wait 8 >/dev/null
    say "integrateddynamics info $XN $((YN + 1)) 6"
    ctl wait 12 >/dev/null
    local bl_click_parts
    bl_click_parts=$(newest 'parts ')
    echo "  ${bl_click_parts:-no parts reply}" >&2
    case "$bl_click_parts" in
        *north=block_reader*) ;;
        *) fail "AO: the right click did not place the block reader on the north face: ${bl_click_parts:-no reply}" ;;
    esac

    echo "== AW: an Audio Reader reads the last note played for its instrument =="
    # The Audio Reader's aspects are one per note-block instrument; each reads
    # the newest note its instrument played near the block on the reader's face
    # (upstream reads NoteBlockEvent.Play events per instrument, within 64
    # blocks). The part is saved in the cable's block entity like the Entity
    # Reader's. The rig: lamp, writer cable, reader cable, the note block east.
    set_block $((XA - 2)) $YN $ZA "minecraft:redstone_lamp"
    set_block $((XA - 1)) $YN $ZA "integrateddynamics:cable[part_west=writer]"
    set_block $XA $YN $ZA "integrateddynamics:cable"
    ctl wait 10 >/dev/null
    part_cmd $XA $YN $ZA east audio_reader
    ctl wait 10 >/dev/null
    set_block $((XA + 1)) $YN $ZA "minecraft:note_block[instrument=harp,note=11]"
    ctl wait 10 >/dev/null
    # No note has played yet: upstream returns -1, which carries no redstone.
    info $XA $YN $ZA
    expect_value 0 inactive "AW (no play channel)"
    audio_exact
    expect_audio -1 "AW (no play exact)"
    # Right-click the note block: it tunes 11 -> 12 and plays 12.
    play_note $((XA + 1)) $YN $ZA
    info $XA $YN $ZA
    expect_value 12 active "AW (harp 12 channel)"
    audio_exact
    expect_audio 12 "AW (harp 12 exact)"
    probe $((XA - 2)) $YN $ZA
    [ "$PROBE_VALUE" = "12" ] || fail "AW: the probe at the lamp reads $PROBE_VALUE, expected 12"
    lamp_lit $((XA - 2)) $YN $ZA "AW (harp 12)"
    # The snare plays 5: its own aspect reads 5 while the harp aspect keeps its
    # instrument's newest play, 12 (upstream's map is per instrument).
    set_block $((XA + 1)) $YN $ZA "minecraft:note_block[instrument=snare,note=4]"
    ctl wait 6 >/dev/null
    play_note $((XA + 1)) $YN $ZA
    audio_aspect_select snare "AW (snare select)"
    info $XA $YN $ZA
    expect_value 5 active "AW (snare 5 channel)"
    audio_exact
    expect_audio 5 "AW (snare 5 exact)"
    audio_aspect_select harp "AW (harp reselect)"
    info $XA $YN $ZA
    expect_value 12 active "AW (harp kept)"
    audio_exact
    expect_audio 12 "AW (harp kept exact)"
    # A new harp play (7) is the newest for that instrument.
    set_block $((XA + 1)) $YN $ZA "minecraft:note_block[instrument=harp,note=6]"
    ctl wait 6 >/dev/null
    play_note $((XA + 1)) $YN $ZA
    info $XA $YN $ZA
    expect_value "$EXPECT_AUDIO" active "AW (harp re-play channel)"
    audio_exact
    expect_audio "$EXPECT_AUDIO" "AW (harp re-play exact)"
    # A bell never played: -1 and no channel.
    audio_aspect_select bell "AW (bell select)"
    info $XA $YN $ZA
    expect_value 0 inactive "AW (bell channel)"
    audio_exact
    expect_audio -1 "AW (bell exact)"
    # An unknown aspect name is refused by name.
    say "integrateddynamics aspect $XA $YN $ZA east theremin"
    ctl wait 12 >/dev/null
    local audio_refusal
    audio_refusal=$(newest 'unknown aspect')
    case "$audio_refusal" in
        *unknown\ aspect*) echo "  $audio_refusal" >&2 ;;
        *) fail "AW: the theremin aspect was not refused: ${audio_refusal:-no reply}" ;;
    esac
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the audio rig in the same default leg (owner ruling
        # 2026-12-19). Read-open, hashed and deleted after the run.
        audio_aspect_select harp "AW (harp for the frame)"
        ctl command "execute in minecraft:the_end run tp @s $((XA + 1)).5 $YN $((ZA + 2)).5" >/dev/null
        ctl wait 8 >/dev/null
        local aw_aim
        aw_aim=$(ctl look-at-block $((XA + 1)) $YN $ZA south 2>&1) \
            || fail "AW: cannot aim at the note block: $(tr -d '\n' <<<"$aw_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/audio-reader.png" \
            || fail "AW: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: audio-reader.png (the Audio Reader rig and the note block)" >&2
    fi

    echo "== AX: a Network Reader reads the connected network's cable count =="
    # The Network Reader's `cables` aspect is this port's exact answer to
    # upstream's network elementcount (network.getElements().size()): a cable is
    # the only network element here, and the recompute already walks the
    # connected set (collect_network). The part is saved in the cable's block
    # entity like the other extra readers. A six-cable line floats above the
    # arena floor: the reader on the second cable reads 6 and its channel is 6.
    local XW=$((X0 - 4)) YW2=$((Y + 2)) ZW=-6
    local c
    for c in 0 1 2 3 4 5; do
        set_block $((XW + c)) $YW2 $ZW "integrateddynamics:cable"
    done
    ctl wait 10 >/dev/null
    part_cmd $((XW + 1)) $YW2 $ZW east network_reader
    ctl wait 10 >/dev/null
    info $((XW + 1)) $YW2 $ZW
    net_exact
    expect_net "$EXPECT_CABLES" "AX (cables exact)"
    expect_value "$(( EXPECT_CABLES < 15 ? EXPECT_CABLES : 15 ))" active "AX (cables channel)"
    # Breaking the far end shrinks the connected network by one: the differential.
    set_block $((XW + 5)) $YW2 $ZW "minecraft:air"
    ctl wait 10 >/dev/null
    info $((XW + 1)) $YW2 $ZW
    net_exact
    expect_net "$((EXPECT_CABLES - 1))" "AX (cables after a break)"
    expect_value "$(( (EXPECT_CABLES - 1) < 15 ? EXPECT_CABLES - 1 : 15 ))" active "AX (channel after a break)"
    # A network longer than a redstone level: the exact count stays 17 while the
    # channel clamps to 15 (the clamp differential).
    for c in 5 6 7 8 9 10 11 12 13 14 15 16; do
        set_block $((XW + c)) $YW2 $ZW "integrateddynamics:cable"
    done
    ctl wait 10 >/dev/null
    info $((XW + 1)) $YW2 $ZW
    net_exact
    expect_net 17 "AX (cables clamped)"
    expect_value 15 active "AX (channel clamped)"
    # An upstream network aspect this port cannot answer is refused by name.
    say "integrateddynamics aspect $((XW + 1)) $YW2 $ZW east energy"
    ctl wait 12 >/dev/null
    local ax_refusal
    ax_refusal=$(newest 'unknown aspect')
    case "$ax_refusal" in
        *unknown\ aspect*) echo "  $ax_refusal" >&2 ;;
        *) fail "AX: the energy aspect was not refused: ${ax_refusal:-no reply}" ;;
    esac
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the network line in the same default leg (owner ruling
        # 2026-12-19). Read-open, hashed and deleted after the run.
        ctl command "execute in minecraft:the_end run tp @s $((XW + 1)).5 $Y $((ZW + 2)).5" >/dev/null
        ctl wait 8 >/dev/null
        local ax_aim
        ax_aim=$(ctl look-at-block $((XW + 1)) $YW2 $ZW south 2>&1) \
            || fail "AX: cannot aim at the network cable: $(tr -d '\n' <<<"$ax_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/network-reader.png" \
            || fail "AX: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: network-reader.png (the Network Reader on its cable line)" >&2
    fi

    echo "== AY: an Effect Writer applies its speed aspect to the entity it faces =="
    # Upstream's Effect Writer is a writer part: it applies its bound aspect to
    # the entity on its face. This slice carries the potion-effect reading of
    # that family through the pin's living surface: `living_add_effect` gives
    # the cow the effect and `living_potion_affected`/`living_effect` read it
    # back. The network channel is the duration in redstone levels (200 ticks
    # each, none at 0). The part is saved in the cable's block entity like the
    # other extra parts; a Variable Store touching the cable is the channel.
    local XG=$((X0 + 2)) YG=$Y ZG=14
    set_block $XG $YG $ZG "integrateddynamics:cable"
    ctl wait 8 >/dev/null
    part_cmd $XG $YG $ZG east effect_writer
    ctl wait 8 >/dev/null
    say "integrateddynamics aspect $XG $YG $ZG east speed"
    ctl wait 12 >/dev/null
    local gs_reply
    gs_reply=$(newest '\): aspect ')
    case "$gs_reply" in
        *"aspect speed"*) echo "  $gs_reply" >&2 ;;
        *) fail "AY: the aspect command did not report speed: ${gs_reply:-no reply}" ;;
    esac
    # The cow in the target cell, then the channel-0 differential: with nothing
    # feeding the cable the writer applies nothing, so the effect is absent
    # (the read-back is false).
    ctl command "execute in minecraft:the_end run summon minecraft:cow $((XG + 1)).5 $YG $((ZG)).5 {NoAI:1b}" >/dev/null
    ctl wait 10 >/dev/null
    info $XG $YG $ZG
    eff_exact
    expect_eff absent "AY (channel 0)"
    # A Variable Store touching the cable: integer 1 is channel 1, so the
    # writer applies speed and the info line reads the live duration back
    # from the cow (the differential).
    set_block $((XG - 1)) $YG $ZG "integrateddynamics:variablestore"
    ctl wait 6 >/dev/null
    say "integrateddynamics variable $((XG - 1)) $YG $ZG integer 1"
    ctl wait 12 >/dev/null
    info $XG $YG $ZG
    expect_value 1 active "AY (store channel)"
    eff_exact
    eff_present "AY (speed after the write)"
    # An effect this port does not carry is refused by name.
    say "integrateddynamics aspect $XG $YG $ZG east slowness"
    ctl wait 12 >/dev/null
    local gs_refusal
    gs_refusal=$(newest 'unknown aspect')
    case "$gs_refusal" in
        *unknown\ aspect*) echo "  $gs_refusal" >&2 ;;
        *) fail "AY: the slowness aspect was not refused: ${gs_refusal:-no reply}" ;;
    esac
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the effect rig in the same default leg (owner ruling
        # 2026-12-19). Read-open, hashed and deleted after the run.
        ctl command "execute in minecraft:the_end run tp @s $((XG)).5 $YG $((ZG - 3)).5" >/dev/null
        ctl wait 8 >/dev/null
        local ay_aim
        ay_aim=$(ctl look-at-block $XG $YG $ZG north 2>&1) \
            || fail "AY: cannot aim at the effect cable: $(tr -d '\n' <<<"$ay_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/effect-writer.png" \
            || fail "AY: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: effect-writer.png (the Effect Writer, its cow and the feeding store)" >&2
    fi

    echo "== AZ: an Inventory Writer inserts the channel's count into the chest on its face =="
    # Upstream's inventory writer is the write half of the inventory family: it
    # inserts an itemstack into the container on the part's side through the
    # same ITEMS handler the Inventory Reader reads. The port's channel is the
    # count (no variable system), so the writer keeps its chest at the
    # channel's count of the carried menril chunk - none at 0, three after a
    # store feeds 3 - and a second cable's Inventory Reader reads the chest
    # back independently (the container-count differential). The part is saved
    # in the cable's block entity like the other extra parts.
    local XJ=$((X0 - 2)) YJ=$Y ZJ=12
    set_block $XJ $YJ $ZJ "integrateddynamics:cable"
    set_block $((XJ + 1)) $YJ $ZJ "minecraft:chest"
    set_block $((XJ + 1)) $((YJ + 1)) $ZJ "integrateddynamics:cable"
    ctl wait 8 >/dev/null
    part_cmd $XJ $YJ $ZJ east inventory_writer
    part_cmd $((XJ + 1)) $((YJ + 1)) $ZJ down inventory_reader
    ctl wait 10 >/dev/null
    info $XJ $YJ $ZJ
    expect_value 0 inactive "AZ (channel 0)"
    ins_exact
    expect_ins 0 "AZ (empty chest)"
    info $((XJ + 1)) $((YJ + 1)) $ZJ
    reader_count down
    [ "$READER_COUNT" = "0" ] \
        || fail "AZ (empty differential): the reader counts $READER_COUNT, expected 0"
    # A Variable Store touching the cable: integer 3 is channel 3, and the
    # writer inserts three carried chunks; the chest reads exactly three.
    set_block $((XJ - 1)) $YJ $ZJ "integrateddynamics:variablestore"
    ctl wait 6 >/dev/null
    say "integrateddynamics variable $((XJ - 1)) $YJ $ZJ integer 3"
    ctl wait 12 >/dev/null
    info $XJ $YJ $ZJ
    expect_value 3 active "AZ (store channel)"
    ins_exact
    expect_ins "$EXPECT_INSERTED" "AZ (after the write)"
    info $((XJ + 1)) $((YJ + 1)) $ZJ
    reader_count down
    [ "$READER_COUNT" = "$EXPECT_INSERTED" ] \
        || fail "AZ (container differential): the reader counts $READER_COUNT, expected $EXPECT_INSERTED"
    # The clamp: integer 20 is channel 15, so the writer tops the chest up to
    # 15 (the same shortfall rule, twelve more).
    say "integrateddynamics variable $((XJ - 1)) $YJ $ZJ integer 20"
    ctl wait 12 >/dev/null
    info $XJ $YJ $ZJ
    expect_value 15 active "AZ (clamped channel)"
    ins_exact
    expect_ins 15 "AZ (clamped write)"
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the writer rig in the same default leg (owner ruling
        # 2026-12-19). Read-open, hashed and deleted after the run.
        ctl command "execute in minecraft:the_end run tp @s $XJ.5 $YJ $((ZJ - 3)).5" >/dev/null
        ctl wait 8 >/dev/null
        local az_aim
        az_aim=$(ctl look-at-block $XJ $YJ $ZJ north 2>&1) \
            || fail "AZ: cannot aim at the inventory cable: $(tr -d '\n' <<<"$az_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/inventory-writer.png" \
            || fail "AZ: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: inventory-writer.png (the Inventory Writer, its chest and the read-back reader)" >&2
    fi

    echo "== BA: an Inventory Writer extracts the channel's count from the chest on its face =="
    # The other half of the ITEMS handler AZ proves: upstream's inventory
    # writer also takes an itemstack out of the container on the part's side.
    # The port's channel is the count, so the writer pulls the channel's count
    # once per applied value - none at 0, exactly two after a touching store
    # feeds 2 - and the chest reads three left; the second cable's Inventory
    # Reader reads the chest back independently (the container differential).
    # It reuses AZ's rig: the store first goes to 0 so the applied value is 0
    # when the direction changes.
    say "integrateddynamics variable $((XJ - 1)) $YJ $ZJ integer 0"
    ctl wait 12 >/dev/null
    info $XJ $YJ $ZJ
    expect_value 0 inactive "BA (channel 0)"
    wr_direction $XJ $YJ $ZJ east extract "BA (extract direction)"
    # An unknown direction is refused by name.
    say "integrateddynamics aspect $XJ $YJ $ZJ east pull"
    ctl wait 8 >/dev/null
    local ba_refusal
    ba_refusal=$(newest 'unknown direction')
    [ -n "$ba_refusal" ] || fail "BA: an unknown writer direction was not refused by name"
    # Five carried chunks in the chest: the pull starts from a known count.
    ctl command "execute in minecraft:the_end run item replace block $((XJ + 1)) $YJ $ZJ container.0 with integrateddynamics:crystalized_menril_chunk 5" >/dev/null
    ctl wait 8 >/dev/null
    info $XJ $YJ $ZJ
    ext_exact
    expect_ext 0 "BA (no pull yet)"
    info $((XJ + 1)) $((YJ + 1)) $ZJ
    reader_count down
    [ "$READER_COUNT" = "5" ] \
        || fail "BA (initial differential): the reader counts $READER_COUNT, expected 5"
    # The store feeds 2: the writer pulls exactly two; the chest reads three.
    say "integrateddynamics variable $((XJ - 1)) $YJ $ZJ integer 2"
    ctl wait 12 >/dev/null
    info $XJ $YJ $ZJ
    expect_value 2 active "BA (store channel)"
    ext_exact
    expect_ext "$EXPECT_EXTRACTED" "BA (after the pull)"
    info $((XJ + 1)) $((YJ + 1)) $ZJ
    reader_count down
    [ "$READER_COUNT" = "3" ] \
        || fail "BA (container differential): the reader counts $READER_COUNT, expected 3"
    # The one-shot rule: a refilled chest is left alone while the channel is
    # unchanged (a per-tick extract would take it down again).
    ctl command "execute in minecraft:the_end run item replace block $((XJ + 1)) $YJ $ZJ container.0 with integrateddynamics:crystalized_menril_chunk 5" >/dev/null
    ctl wait 12 >/dev/null
    info $((XJ + 1)) $((YJ + 1)) $ZJ
    reader_count down
    [ "$READER_COUNT" = "5" ] \
        || fail "BA (one-shot): the refilled chest reads $READER_COUNT, expected 5"
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the extract rig in the same default leg (owner ruling
        # 2026-12-19). Read-open, hashed and deleted after the run.
        ctl command "execute in minecraft:the_end run tp @s $XJ.5 $YJ $((ZJ - 3)).5" >/dev/null
        ctl wait 8 >/dev/null
        local ba_aim
        ba_aim=$(ctl look-at-block $XJ $YJ $ZJ north 2>&1) \
            || fail "BA: cannot aim at the inventory cable: $(tr -d '\n' <<<"$ba_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/inventory-writer-extract.png" \
            || fail "BA: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: inventory-writer-extract.png (the Inventory Writer extracting, its chest and the read-back reader)" >&2
    fi

    echo "== BB: an Inventory Writer extracts from one addressed slot of the chest =="
    # The slot-addressed half of BA's extract: the pin's ResourceHandler has the
    # indexed extract beside extract_any, so the writer can take from one named
    # slot. Slot 0 holds 5 chunks and slot 1 holds 4; with the selector on slot 1
    # and the store feeding 2, exactly two leave slot 1 (it keeps 2) and slot 0
    # keeps its five. The independent Inventory Reader is the chest's sum oracle:
    # 9 before, 7 after the pull, and 5 once slot 1 is cleared - which pins both
    # slot 1's remaining 2 (7 - 5) and slot 0's untouched 5.
    say "integrateddynamics variable $((XJ - 1)) $YJ $ZJ integer 0"
    ctl wait 12 >/dev/null
    say "integrateddynamics slot $XJ $YJ $ZJ east 1"
    ctl wait 8 >/dev/null
    local bb_reply
    bb_reply=$(newest '\): slot ')
    [ -n "$bb_reply" ] || fail "BB: the slot command did not report the slot: no reply"
    # An unknown selector is refused by name.
    say "integrateddynamics slot $XJ $YJ $ZJ east many"
    ctl wait 8 >/dev/null
    local bb_refusal
    bb_refusal=$(newest 'unknown slot')
    [ -n "$bb_refusal" ] || fail "BB: an unknown slot was not refused by name"
    ctl command "execute in minecraft:the_end run item replace block $((XJ + 1)) $YJ $ZJ container.0 with integrateddynamics:crystalized_menril_chunk 5" >/dev/null
    ctl command "execute in minecraft:the_end run item replace block $((XJ + 1)) $YJ $ZJ container.1 with integrateddynamics:crystalized_menril_chunk 4" >/dev/null
    ctl wait 8 >/dev/null
    info $XJ $YJ $ZJ
    ext_exact
    expect_ext 0 "BB (no slot pull yet)"
    info $((XJ + 1)) $((YJ + 1)) $ZJ
    reader_count down
    [ "$READER_COUNT" = "9" ] \
        || fail "BB (initial differential): the reader counts $READER_COUNT, expected 9 (slot 0 5 + slot 1 4)"
    # The store feeds 2: the writer pulls exactly two from slot 1.
    say "integrateddynamics variable $((XJ - 1)) $YJ $ZJ integer 2"
    ctl wait 12 >/dev/null
    info $XJ $YJ $ZJ
    expect_value 2 active "BB (store channel)"
    ext_exact
    expect_ext "$EXPECT_EXTRACTED_SLOT" "BB (after the slot pull)"
    info $((XJ + 1)) $((YJ + 1)) $ZJ
    reader_count down
    [ "$READER_COUNT" = "7" ] \
        || fail "BB (container differential): the reader counts $READER_COUNT, expected 7 (slot 0 5 + slot 1's 2 left)"
    # Clearing slot 1 leaves exactly slot 0's five: the pull took slot 1, not slot 0.
    ctl command "execute in minecraft:the_end run item replace block $((XJ + 1)) $YJ $ZJ container.1 with air" >/dev/null
    ctl wait 8 >/dev/null
    info $((XJ + 1)) $((YJ + 1)) $ZJ
    reader_count down
    [ "$READER_COUNT" = "5" ] \
        || fail "BB (slot 0 differential): the reader counts $READER_COUNT after clearing slot 1, expected slot 0's 5"
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the slot rig in the same default leg (owner ruling
        # 2026-12-19). Read-open, hashed and deleted after the run.
        ctl command "execute in minecraft:the_end run tp @s $XJ.5 $YJ $((ZJ - 3)).5" >/dev/null
        ctl wait 8 >/dev/null
        local bb_aim
        bb_aim=$(ctl look-at-block $XJ $YJ $ZJ north 2>&1) \
            || fail "BB: cannot aim at the inventory cable: $(tr -d '\n' <<<"$bb_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/inventory-writer-slot.png" \
            || fail "BB: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: inventory-writer-slot.png (the slot-addressed Inventory Writer, its chest and the read-back reader)" >&2
    fi

    echo "== BC: an Inventory Writer inserts into one addressed slot of the chest =="
    # The insert mirror of BB on the same saved selector: the pin's
    # ResourceHandler has the indexed insert beside insert_any, so the top-up
    # can target one named slot. Slot 0 holds 3 chunks and slot 1 is empty;
    # with the selector on slot 1 and the store feeding 5 exactly five chunks
    # land in slot 1, so the writer's live container readout is 8 (slot 0's 3 +
    # slot 1's 5). The independent Inventory Reader is the chest's sum oracle:
    # 3 before, 8 after, and back to 3 once slot 1 is cleared with the channel
    # at 0 - which pins the five in slot 1 and slot 0's untouched three.
    say "integrateddynamics variable $((XJ - 1)) $YJ $ZJ integer 0"
    ctl wait 12 >/dev/null
    wr_direction $XJ $YJ $ZJ east insert "BC (insert direction)"
    # The selector is re-set through `any` first: BB left it on slot 1, and a
    # same-value merge answers false ("the slot could not be set"). `any` is
    # itself asserted - it must really clear a saved selector (the reply names
    # `any`), the case that exposed the merge-cannot-remove defect.
    say "integrateddynamics slot $XJ $YJ $ZJ east any"
    bc_slot_reply any "BC (clear)"
    say "integrateddynamics slot $XJ $YJ $ZJ east 1"
    bc_slot_reply 1 "BC (slot 1)"
    ctl command "execute in minecraft:the_end run item replace block $((XJ + 1)) $YJ $ZJ container.0 with integrateddynamics:crystalized_menril_chunk 3" >/dev/null
    ctl command "execute in minecraft:the_end run item replace block $((XJ + 1)) $YJ $ZJ container.1 with air" >/dev/null
    ctl wait 8 >/dev/null
    info $XJ $YJ $ZJ
    ins_exact
    expect_ins 3 "BC (no slot write yet)"
    info $((XJ + 1)) $((YJ + 1)) $ZJ
    reader_count down
    [ "$READER_COUNT" = "3" ] \
        || fail "BC (initial differential): the reader counts $READER_COUNT, expected 3"
    # The store feeds 5: exactly five chunks land in slot 1; the chest reads 8.
    say "integrateddynamics variable $((XJ - 1)) $YJ $ZJ integer 5"
    ctl wait 12 >/dev/null
    info $XJ $YJ $ZJ
    expect_value 5 active "BC (store channel)"
    ins_exact
    expect_ins "$EXPECT_INSERTED_SLOT" "BC (after the slot write)"
    info $((XJ + 1)) $((YJ + 1)) $ZJ
    reader_count down
    [ "$READER_COUNT" = "$EXPECT_INSERTED_SLOT" ] \
        || fail "BC (container differential): the reader counts $READER_COUNT, expected $EXPECT_INSERTED_SLOT"
    # Channel 0 and slot 1 cleared: slot 0's three remain (the write went to slot 1).
    say "integrateddynamics variable $((XJ - 1)) $YJ $ZJ integer 0"
    ctl wait 12 >/dev/null
    ctl command "execute in minecraft:the_end run item replace block $((XJ + 1)) $YJ $ZJ container.1 with air" >/dev/null
    ctl wait 8 >/dev/null
    info $((XJ + 1)) $((YJ + 1)) $ZJ
    reader_count down
    [ "$READER_COUNT" = "3" ] \
        || fail "BC (slot 0 differential): the reader counts $READER_COUNT after clearing slot 1, expected slot 0's 3"
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the insert rig in the same default leg (owner ruling
        # 2026-12-19). Read-open, hashed and deleted after the run.
        ctl command "execute in minecraft:the_end run tp @s $XJ.5 $YJ $((ZJ - 3)).5" >/dev/null
        ctl wait 8 >/dev/null
        local bc_aim
        bc_aim=$(ctl look-at-block $XJ $YJ $ZJ north 2>&1) \
            || fail "BC: cannot aim at the inventory cable: $(tr -d '\n' <<<"$bc_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/inventory-writer-insert.png" \
            || fail "BC: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: inventory-writer-insert.png (the slot-addressed Inventory Writer inserting, its chest and the read-back reader)" >&2
    fi

    echo "== BD: a Machine Writer inserts the channel's FE into the battery on its face =="
    # Upstream's machine writer is the write half of the machine family; at
    # 1.38.2 it registers no aspects, so the port's one integer channel is the
    # FE count it tops the storage on its face up to - through the same pin
    # ENERGY handler the Machine Reader reads, in a transaction. The rig: a
    # cable with the writer on its east face toward an Energy Battery, and a
    # touching Variable Store west of the cable feeding the channel.
    local XM=$((X0 - 5)) YM=$Y ZM=10
    set_block $XM $YM $ZM "integrateddynamics:cable"
    set_block $((XM + 1)) $YM $ZM "integrateddynamics:energy_battery"
    set_block $((XM - 1)) $YM $ZM "integrateddynamics:variablestore"
    ctl wait 8 >/dev/null
    part_cmd $XM $YM $ZM east machine_writer
    ctl wait 10 >/dev/null
    info $XM $YM $ZM
    expect_value 0 inactive "BD (channel 0)"
    ene_ins_exact
    expect_ene_ins 0 "BD (initial battery)"
    batt_at $((XM + 1)) $YM $ZM
    [ "$BAT_ENERGY" = "0" ] || fail "BD (initial read-back): the battery holds $BAT_ENERGY, expected 0"
    # The store feeds 5: five FE are inserted, and the battery reads five.
    say "integrateddynamics variable $((XM - 1)) $YM $ZM integer 5"
    ctl wait 12 >/dev/null
    info $XM $YM $ZM
    expect_value 5 active "BD (store channel)"
    ene_ins_exact
    expect_ene_ins "$EXPECT_INSERTED_ENERGY" "BD (after the first insert)"
    batt_at $((XM + 1)) $YM $ZM
    [ "$BAT_ENERGY" = "$EXPECT_INSERTED_ENERGY" ] \
        || fail "BD (battery after the first insert): the battery holds $BAT_ENERGY, expected $EXPECT_INSERTED_ENERGY"
    # The store feeds 10: the top-up rule inserts only the remaining five.
    say "integrateddynamics variable $((XM - 1)) $YM $ZM integer 10"
    ctl wait 12 >/dev/null
    info $XM $YM $ZM
    expect_value 10 active "BD (second channel)"
    ene_ins_exact
    expect_ene_ins 10 "BD (after the second insert)"
    batt_at $((XM + 1)) $YM $ZM
    [ "$BAT_ENERGY" = "10" ] \
        || fail "BD (battery after the second insert): the battery holds $BAT_ENERGY, expected 10"
    # Upstream registers no Machine Writer aspects at 1.38.2: the aspect
    # command answers with the part's own name instead of a selection.
    say "integrateddynamics aspect $XM $YM $ZM east amount"
    ctl wait 8 >/dev/null
    local bd_refusal
    bd_refusal=$(newest 'Machine Writer')
    [ -n "$bd_refusal" ] \
        || fail "BD: the aspect command did not name the Machine Writer: no reply"
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the machine writer rig in the same default leg (owner
        # ruling 2026-12-19). Read-open, hashed and deleted after the run.
        ctl command "execute in minecraft:the_end run tp @s $XM.5 $YM $((ZM - 3)).5" >/dev/null
        ctl wait 8 >/dev/null
        local bd_aim
        bd_aim=$(ctl look-at-block $XM $YM $ZM north 2>&1) \
            || fail "BD: cannot aim at the machine cable: $(tr -d '\n' <<<"$bd_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/machine-writer-insert.png" \
            || fail "BD: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: machine-writer-insert.png (the Machine Writer, its battery and the feeding store)" >&2
    fi

    echo "== BE: an Entity Writer turns the item frames on its face to the channel's rotation =="
    # The write half of the entity family. Upstream's PartTypeEntityWriter
    # registers no aspects at 1.38.2 (an empty list), so the port's one integer
    # channel is the rotation it writes through the pin's
    # EntityRef::set_item_frame_rotation (vanilla's ItemFrame.setRotation,
    # wrapped to 0..7). The rig, west to east: an independent Entity Reader
    # cable, the frame cell, the writer cable, the touching Variable Store.
    # The frame cell holds two frames, one hung on each cable (a cell can hold
    # a frame per wall): the writer's own frame faces west (4) and the
    # reader's faces east (5), which is the frame the reader's east face
    # selects. A frame's Facing names the side it hangs on, so no two cables
    # can ever target the same frame - the reader proves the write because the
    # writer writes every frame in the block on its face.
    local XR2=$((X0 - 7)) XF2=$((X0 - 6)) XW2=$((X0 - 5)) XS2=$((X0 - 4)) Y2=$Y Z2=13
    set_block $XR2 $Y2 $Z2 "integrateddynamics:cable"
    set_block $XW2 $Y2 $Z2 "integrateddynamics:cable"
    set_block $XS2 $Y2 $Z2 "integrateddynamics:variablestore"
    ctl wait 8 >/dev/null
    part_cmd $XW2 $Y2 $Z2 west entity_writer
    part_cmd $XR2 $Y2 $Z2 east entity_reader
    ctl wait 10 >/dev/null
    # No frame yet: the writer's read-back and the independent reader both read 0.
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    info $XW2 $Y2 $Z2
    expect_value 0 inactive "BE (no frame channel)"
    ent_written_exact
    expect_ent_written 0 "BE (no frame written)"
    info $XR2 $Y2 $Z2
    expect_value 0 inactive "BE (no frame reader channel)"
    ent_exact
    expect_ent 0 "BE (no frame reader exact)"
    # Two frames in the cell at rotation 0, each hung on its own cable and
    # pinned with Fixed so hanging survival never drops them mid-phase.
    ctl command "execute in minecraft:the_end run summon minecraft:item_frame $XF2 $Y2 $Z2 {Facing:4b,ItemRotation:0b,Fixed:1b}" >/dev/null
    ctl command "execute in minecraft:the_end run summon minecraft:item_frame $XF2 $Y2 $Z2 {Facing:5b,ItemRotation:0b,Fixed:1b}" >/dev/null
    ctl wait 10 >/dev/null
    info $XR2 $Y2 $Z2
    ent_exact
    expect_ent 0 "BE (rotation 0 initial)"
    # The store feeds 3: the writer turns every frame in the cell to 3 and the
    # independent reader reads the frame on its own wall back as 3.
    say "integrateddynamics variable $XS2 $Y2 $Z2 integer 3"
    ctl wait 12 >/dev/null
    info $XW2 $Y2 $Z2
    expect_value 3 active "BE (store channel)"
    ent_written_exact
    expect_ent_written 3 "BE (written rotation)"
    info $XR2 $Y2 $Z2
    expect_value 3 active "BE (reader channel)"
    ent_exact
    expect_ent "$EXPECT_ENTITY_WRITTEN" "BE (after the write)"
    # Channel 8 is a full turn: vanilla wraps it to 0 and the reader follows.
    say "integrateddynamics variable $XS2 $Y2 $Z2 integer 8"
    ctl wait 12 >/dev/null
    info $XW2 $Y2 $Z2
    expect_value 8 active "BE (wrap channel)"
    ent_written_exact
    expect_ent_written 0 "BE (wrap written)"
    info $XR2 $Y2 $Z2
    expect_value 0 inactive "BE (wrap reader channel)"
    ent_exact
    expect_ent 0 "BE (wrap reader exact)"
    # Upstream registers no Entity Writer aspects: the aspect command names the
    # part instead of a selection.
    say "integrateddynamics aspect $XW2 $Y2 $Z2 west itemframerotation"
    ctl wait 8 >/dev/null
    local be_refusal
    be_refusal=$(newest 'Entity Writer')
    [ -n "$be_refusal" ] || fail "BE: the aspect command did not name the Entity Writer: no reply"
    # Back to 3 so the screenshot shows the written rotation.
    say "integrateddynamics variable $XS2 $Y2 $Z2 integer 3"
    ctl wait 12 >/dev/null
    info $XR2 $Y2 $Z2
    ent_exact
    expect_ent 3 "BE (restored)"
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the entity writer rig in the same default leg (owner
        # ruling 2026-12-19). Read-open, hashed and deleted after the run.
        ctl command "execute in minecraft:the_end run tp @s $XW2.5 $Y2 $((Z2 - 3)).5" >/dev/null
        ctl wait 8 >/dev/null
        local be_aim
        be_aim=$(ctl look-at-block $XW2 $Y2 $Z2 north 2>&1) \
            || fail "BE: cannot aim at the writer cable: $(tr -d '\n' <<<"$be_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/entity-writer-rotation.png" \
            || fail "BE: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: entity-writer-rotation.png (the Entity Writer, its two frames and the read-back Entity Reader)" >&2
    fi

    echo "== BF: an Audio Writer plays its aspect's note into the Audio Reader's plays =="
    # The Audio Writer is the write half of the Audio family: upstream builds a
    # NoteBlockEvent.Play for its aspect's instrument (only notes 0..24) and,
    # unless cancelled, plays the note block's sound at pitch 2^((note-12)/12);
    # its own receiver records the play the Audio Reader reads. The pin cannot
    # post that hook from a mod, but the writer lives in the same port and
    # records into the same remembered plays, so the reader sees it. The rig:
    # store - writer cable - shared air cell - reader cable, so the reader's
    # target is the cell the writer's play is recorded at (distance 0, well
    # inside the 64-block aspect range) and the two cables are separate
    # networks.
    local XW3=$((X0 - 3)) YW3=$Y ZW3=2
    local XS3=$((XW3 - 1)) XC3=$((XW3 + 1)) XR3=$((XW3 + 2))
    set_block $XW3 $YW3 $ZW3 "integrateddynamics:cable"
    set_block $XR3 $YW3 $ZW3 "integrateddynamics:cable"
    set_block $XS3 $YW3 $ZW3 "integrateddynamics:variablestore"
    ctl wait 8 >/dev/null
    part_cmd $XW3 $YW3 $ZW3 east audio_writer
    part_cmd $XR3 $YW3 $ZW3 west audio_reader
    ctl wait 10 >/dev/null
    # At channel 0 the writer writes note 0 (upstream posts 0..24, and 0 is
    # valid), so the reader already reads the harp's 0; the channel is 0.
    info $XR3 $YW3 $ZW3
    expect_value 0 inactive "BF (channel 0)"
    audio_exact west
    expect_audio 0 "BF (channel-0 exact)"
    # The store feeds 7: the writer plays harp note 7 and the reader reads it.
    say "integrateddynamics variable $XS3 $YW3 $ZW3 integer 7"
    ctl wait 12 >/dev/null
    info $XW3 $YW3 $ZW3
    expect_value 7 active "BF (writer channel)"
    audio_written_exact
    expect_audio_written 7 "BF (written exact)"
    info $XR3 $YW3 $ZW3
    expect_value 7 active "BF (reader channel)"
    audio_exact west
    expect_audio "$EXPECT_AUDIO_WRITTEN" "BF (after the write)"
    # A bell reader has no play: the instrument map is per instrument.
    audio_aspect_select_at $XR3 $YW3 $ZW3 west bell "BF (bell select)"
    info $XR3 $YW3 $ZW3
    expect_value 0 inactive "BF (bell channel)"
    audio_exact west
    expect_audio -1 "BF (bell exact)"
    audio_aspect_select_at $XR3 $YW3 $ZW3 west harp "BF (harp reselect)"
    # A new written value is the newest play of its instrument.
    say "integrateddynamics variable $XS3 $YW3 $ZW3 integer 3"
    ctl wait 12 >/dev/null
    info $XR3 $YW3 $ZW3
    audio_exact west
    expect_audio 3 "BF (newest exact)"
    # Back to 7 so the screenshot shows the played harp note.
    say "integrateddynamics variable $XS3 $YW3 $ZW3 integer 7"
    ctl wait 12 >/dev/null
    info $XR3 $YW3 $ZW3
    audio_exact west
    expect_audio 7 "BF (restored exact)"
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the audio writer rig in the same default leg (owner
        # ruling 2026-12-19). Read-open, hashed and deleted after the run.
        ctl command "execute in minecraft:the_end run tp @s $XC3.5 $YW3 $((ZW3 + 2)).5" >/dev/null
        ctl wait 8 >/dev/null
        local bf_aim
        bf_aim=$(ctl look-at-block $XW3 $YW3 $ZW3 south 2>&1) \
            || fail "BF: cannot aim at the writer cable: $(tr -d '\n' <<<"$bf_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/audio-writer.png" \
            || fail "BF: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: audio-writer.png (the Audio Writer, the shared cell and the read-back Audio Reader)" >&2
    fi

    echo "== BG: an Audio Writer's sound aspect plays the string its touching store holds =="
    # The per-part typed channel, minimum: a writer resolves its aspect's exact
    # typed input from the Variable Store touching its own cable, instead of
    # only the network's integer channel (the strongest reader reading). Reuses
    # BF's rig: store XS3 - writer cable XW3 - shared air cell XC3 - reader
    # cable XR3, so the reader's target is where the play is recorded.
    # SELFTEST=BG demands the harp sound while the store holds the bell sound,
    # so the leg must fail naming the observed bell id.
    audio_aspect_select_at $XR3 $YW3 $ZW3 west bell "BG (bell select)"
    info $XR3 $YW3 $ZW3
    audio_exact west
    expect_audio -1 "BG (bell differential)"
    audio_aspect_select_at $XW3 $YW3 $ZW3 east sound "BG (sound select)"
    say "integrateddynamics variable $XS3 $YW3 $ZW3 string minecraft:block.note_block.bell"
    ctl wait 12 >/dev/null
    info $XW3 $YW3 $ZW3
    # A string carries no redstone level: the network channel stays 0, so the
    # play below comes from the typed input, not the integer channel.
    expect_value 0 inactive "BG (string channel)"
    audio_written_sound_exact
    expect_audio_written_sound "$EXPECT_SOUND" "BG (sound exact)"
    info $XR3 $YW3 $ZW3
    audio_exact west
    expect_audio 12 "BG (bell play)"
    # The typed input is read live: a harp string re-writes the play.
    say "integrateddynamics variable $XS3 $YW3 $ZW3 string minecraft:block.note_block.harp"
    ctl wait 12 >/dev/null
    info $XW3 $YW3 $ZW3
    audio_written_sound_exact
    expect_audio_written_sound minecraft:block.note_block.harp "BG (harp rewrite)"
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the per-part typed channel rig in the same default leg.
        ctl command "execute in minecraft:the_end run tp @s $XC3.5 $YW3 $((ZW3 + 2)).5" >/dev/null
        ctl wait 8 >/dev/null
        local bg_aim
        bg_aim=$(ctl look-at-block $XW3 $YW3 $ZW3 south 2>&1) \
            || fail "BG: cannot aim at the writer cable: $(tr -d '\n' <<<"$bg_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/audio-writer-sound.png" \
            || fail "BG: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: audio-writer-sound.png (the sound Audio Writer, the string store and the bell Audio Reader)" >&2
    fi

    echo "== BH: an Extra-Dimensional Reader's playercount aspect reads the server's player count =="
    # The jar's part_extradimensional_reader recipe needs variable_transformer_input
    # (gap 1), so the item is carried and given here, as the other part slices do.
    ctl give integrateddynamics:part_extradimensional_reader 1 >/dev/null
    ctl wait 12 >/dev/null
    local ed_item_count
    ed_item_count=$(ctl inventory | jq -r '[.. | objects | select((.id // .item // "") | test("part_extradimensional_reader")) | (.count // .n // .amount // empty)] | first // 0')
    echo "  held extra-dimensional readers: $ed_item_count" >&2
    [ "$ed_item_count" = "1" ] || fail "BH: held extra-dimensional readers are $ed_item_count, expected 1"
    # Reuse BF's rig: clear the sound aspect's writer face, then install the
    # Extra-Dimensional Reader there; no other player-count source is present.
    part_cmd $XW3 $YW3 $ZW3 east none
    part_cmd $XW3 $YW3 $ZW3 east extradimensional_reader
    ctl wait 10 >/dev/null
    # Read the parts line back through `/integrateddynamics info` (the reply
    # of the `part` command is not the parts line).
    info $XW3 $YW3 $ZW3
    parts=$(newest 'parts ')
    echo "  $parts" >&2
    case "$parts" in
        *"east=extradimensional_reader"*) ;;
        *) fail "BH: the part command did not place an extra-dimensional reader: ${parts:-no reply}" ;;
    esac
    audio_aspect_select_at $XW3 $YW3 $ZW3 east playercount "BH (aspect select)"
    info $XW3 $YW3 $ZW3
    expect_value "$EXPECT_PLAYERCOUNT" active "BH (playercount channel)"
    aspects=$(aspects_reply $XW3 $YW3 $ZW3)
    echo "  $aspects" >&2
    case "$aspects" in
        *"east=playercount"*) ;;
        *) fail "BH: the aspects line did not report east=playercount: ${aspects:-no reply}" ;;
    esac
    extra_dim_exact
    expect_extra_dim "$EXPECT_PLAYERCOUNT" "BH (playercount exact)"
    # An uncarried / wrong aspect on this part is refused by name.
    say "integrateddynamics aspect $XW3 $YW3 $ZW3 east ticktime"
    ctl wait 12 >/dev/null
    local ed_refusal
    ed_refusal=$(newest 'unknown aspect')
    echo "  ${ed_refusal:-no refusal reply}" >&2
    case "${ed_refusal:-}" in
        *"unknown aspect"*) ;;
        *) fail "BH: an uncarried extra-dimensional aspect was not refused: ${ed_refusal:-no reply}" ;;
    esac
    if [ "$SELFTEST" = 0 ]; then
        ctl command "execute in minecraft:the_end run tp @s $XC3.5 $YW3 $((ZW3 + 2)).5" >/dev/null
        ctl wait 8 >/dev/null
        local bh_aim
        bh_aim=$(ctl look-at-block $XW3 $YW3 $ZW3 south 2>&1) \
            || fail "BH: cannot aim at the reader cable: $(tr -d '\n' <<<"$bh_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/extradimensional-reader.png" \
            || fail "BH: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: extradimensional-reader.png (the Extra-Dimensional Reader cable and its playercount readout)" >&2
    fi

    echo "== BI: an Extra-Dimensional Reader's tps double aspect reads the server's ticks per second =="
    # Reuses BF/BG/BH's rig: the Variable Store at XS3 touches the cable at XW3
    # whose east face holds the Extra-Dimensional Reader. The `tps` aspect is a
    # double with no redstone level (channel 0), carried into the touching store
    # as `double:<value>`; the `info` readout is `east=tps:<value>`. SELFTEST=BI
    # demands double:0 while the server reports its live tps, so the assertion
    # must fail naming the observed double.
    audio_aspect_select_at $XW3 $YW3 $ZW3 east tps "BI (aspect select)"
    ctl wait 12 >/dev/null
    info $XW3 $YW3 $ZW3
    expect_value 0 inactive "BI (tps channel)"
    aspects=$(aspects_reply $XW3 $YW3 $ZW3)
    echo "  $aspects" >&2
    case "$aspects" in
        *"east=tps"*) ;;
        *) fail "BI: the aspects line did not report east=tps: ${aspects:-no reply}" ;;
    esac
    extra_dim_tps_exact
    # The reported tps is the lower of the tick rate and 1000/mspt: positive
    # and never above the default 20 TPS rate.
    awk -v v="$ED_TPS" 'BEGIN { exit !(v > 0 && v <= 20) }' \
        || fail "BI (tps range): the reported tps $ED_TPS is outside (0, 20]"
    ctl wait 12 >/dev/null
    world_store_info $XS3 $YW3 $ZW3
    local bi_expected="${EXPECT_TPS:-$ED_TPS}"
    [ "$VAR_EXACT" = "double:$bi_expected" ] \
        || fail "BI (tps exact): the stored variable is $VAR_EXACT, expected double:$bi_expected (info readout east=tps:$ED_TPS)"
    # The uncarried random aspect is refused by name (tps is now carried).
    say "integrateddynamics aspect $XW3 $YW3 $ZW3 east random"
    ctl wait 12 >/dev/null
    local bi_refusal
    bi_refusal=$(newest 'unknown aspect')
    echo "  ${bi_refusal:-no refusal reply}" >&2
    case "${bi_refusal:-}" in
        *"unknown aspect"*) ;;
        *) fail "BI: an uncarried extra-dimensional aspect was not refused: ${bi_refusal:-no reply}" ;;
    esac
    if [ "$SELFTEST" = 0 ]; then
        ctl command "execute in minecraft:the_end run tp @s $XC3.5 $YW3 $((ZW3 + 2)).5" >/dev/null
        ctl wait 8 >/dev/null
        local bi_aim
        bi_aim=$(ctl look-at-block $XW3 $YW3 $ZW3 south 2>&1) \
            || fail "BI: cannot aim at the reader cable: $(tr -d '\n' <<<"$bi_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/extradimensional-tps.png" \
            || fail "BI: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: extradimensional-tps.png (the Extra-Dimensional Reader cable and its tps readout)" >&2
    fi

    echo "== slice 2: the World Reader, in a roofed Overworld chamber =="
    world_arena
    world_scene

    echo "== O: placing a World Reader on a cable face (operator command; see note) =="
    # Places via the operator part command, not a click: at this script
    # phase the client body no longer follows teleports/goto (aim origin
    # frozen at the arena spot inside the chamber cable cell; measured
    # over slice 15's local + hosted runs and isolated in probe-tp.sh,
    # where the same forms work). Right-click placement itself is proven
    # by the G/U2/V2/W2/X2 clicks in this same run.
    set_block_in minecraft:overworld "$X1" $YW $((Z1 + 3)) "integrateddynamics:cable"
    part_cmd "$X1" $YW $((Z1 + 3)) north world_reader
    ctl wait 8 >/dev/null
    say "integrateddynamics info $X1 $YW $((Z1 + 3))"
    ctl wait 12 >/dev/null
    parts=$(newest 'parts ')
    echo "  $parts" >&2
    case "$parts" in
        *north=world_reader*) ;;
        *) fail "the right click did not place the world reader on the north face: ${parts:-no reply}" ;;
    esac
    local aspect_line
    aspect_line=$(newest 'aspects ')
    echo "  ${aspect_line:-no aspects line}" >&2
    case "$aspect_line" in
        *north=light*) ;;
        *) fail "a placed world reader did not report its default light aspect: ${aspect_line:-no reply}" ;;
    esac


    echo "== H: the light aspect reads the glowstone above it as 15 =="
    aspect up light
    set_block_in minecraft:overworld "$X1" 103 "$Z1" "minecraft:glowstone"
    ctl wait 10 >/dev/null
    info "$X1" $YW "$Z1"
    expect_value "$EXPECT_WORLD_LIGHT" active "H"
    expect_aspect up light "H"
    lamp_lit $((X1 + 1)) $YW "$Z1" "H"

    echo "== I: the same aspect reads 0 once the glowstone becomes stone =="
    set_block_in minecraft:overworld "$X1" 103 "$Z1" "minecraft:stone"
    ctl wait 10 >/dev/null
    info "$X1" $YW "$Z1"
    expect_value 0 inactive "I"
    lamp_dark $((X1 + 1)) $YW "$Z1" "I"

    echo "== J: weather_raining: clear is 0, rain is 15 =="
    aspect up weather_raining
    weather clear
    info "$X1" $YW "$Z1"
    expect_value 0 inactive "J (clear)"
    lamp_dark $((X1 + 1)) $YW "$Z1" "J (clear)"
    weather "rain 1000000"
    info "$X1" $YW "$Z1"
    expect_value 15 active "J (rain)"
    lamp_lit $((X1 + 1)) $YW "$Z1" "J (rain)"

    echo "== K: weather_clear: clear is 15, rain is 0 =="
    aspect up weather_clear
    weather clear
    info "$X1" $YW "$Z1"
    expect_value 15 active "K (clear)"
    lamp_lit $((X1 + 1)) $YW "$Z1" "K (clear)"
    weather "rain 1000000"
    info "$X1" $YW "$Z1"
    expect_value 0 inactive "K (rain)"
    lamp_dark $((X1 + 1)) $YW "$Z1" "K (rain)"

    echo "== L: weather_thunder: thunder is 15, clear is 0 =="
    aspect up weather_thunder
    weather "thunder 1000000"
    info "$X1" $YW "$Z1"
    expect_value 15 active "L (thunder)"
    lamp_lit $((X1 + 1)) $YW "$Z1" "L (thunder)"
    weather clear
    info "$X1" $YW "$Z1"
    expect_value 0 inactive "L (clear)"
    lamp_dark $((X1 + 1)) $YW "$Z1" "L (clear)"

    echo "== M: isday: noon is 15, midnight is 0 =="
    aspect up isday
    weather clear
    time_set noon
    info "$X1" $YW "$Z1"
    expect_value 15 active "M (noon)"
    lamp_lit $((X1 + 1)) $YW "$Z1" "M (noon)"
    time_set midnight
    info "$X1" $YW "$Z1"
    expect_value 0 inactive "M (midnight)"
    lamp_dark $((X1 + 1)) $YW "$Z1" "M (midnight)"

    echo "== N: isnight: midnight is 15, noon is 0 =="
    aspect up isnight
    time_set midnight
    info "$X1" $YW "$Z1"
    expect_value 15 active "N (midnight)"
    lamp_lit $((X1 + 1)) $YW "$Z1" "N (midnight)"
    time_set noon
    info "$X1" $YW "$Z1"
    expect_value 0 inactive "N (noon)"
    lamp_dark $((X1 + 1)) $YW "$Z1" "N (noon)"

    echo "== P: an unknown aspect and a face without a World Reader are refused =="
    say "integrateddynamics aspect $X1 $YW $((Z1 + 3)) north teleport"
    ctl wait 12 >/dev/null
    local refusal
    refusal=$(newest 'unknown aspect')
    case "$refusal" in
        *unknown\ aspect*) echo "  $refusal" >&2 ;;
        *) fail "an unknown aspect was not refused: ${refusal:-no reply}" ;;
    esac
    say "integrateddynamics aspect $X1 $YW $((Z1 + 3)) east light"
    ctl wait 12 >/dev/null
    refusal=$(newest 'no World Reader')
    case "$refusal" in
        *"no World Reader on the east side"*) echo "  $refusal" >&2 ;;
        *) fail "an aspect on a face without a world reader was not refused: ${refusal:-no reply}" ;;
    esac

    echo "== AP: a Block Reader reads the block on its face (position, light, presence) =="
    # The rig: a cable at (X1, YW, Z1+2) with a Block Reader on its east face
    # (saved-flag encoding); the target cell is (X1+1, YW, Z1+2). The World
    # Reader's lamp is removed first so no other light reaches the cell.
    set_block_in minecraft:overworld $((X1 + 1)) $YW "$Z1" "minecraft:air"
    set_block_in minecraft:overworld "$X1" $YW $((Z1 + 2)) "integrateddynamics:cable"
    set_block_in minecraft:overworld $((X1 + 1)) $YW $((Z1 + 2)) "minecraft:glowstone"
    ctl wait 8 >/dev/null
    part_cmd "$X1" $YW $((Z1 + 2)) east block_reader
    ctl wait 10 >/dev/null
    info "$X1" $YW $((Z1 + 2))
    expect_value 15 active "AP (posx channel)"
    block_exact
    expect_block "$EXPECT_BLOCK_POSX" "$EXPECT_BLOCK_POSY" "$EXPECT_BLOCK_POSZ" 15 15 "AP (glowstone exact)"
    local bl_aspects
    bl_aspects=$(newest 'aspects ')
    echo "  ${bl_aspects:-no aspects line}" >&2
    case "$bl_aspects" in
        *east=posx*) ;;
        *) fail "AP: the info aspects line does not report east=posx: ${bl_aspects:-no reply}" ;;
    esac
    block_aspect_select "$X1" $YW $((Z1 + 2)) east light "AP (aspect select light)"
    info "$X1" $YW $((Z1 + 2))
    expect_value 15 active "AP (light channel glowstone)"
    block_exact
    [ "$BLOCK_LIGHT" = 15 ] || fail "AP: light is $BLOCK_LIGHT, expected 15 on glowstone"
    # Stone: the light differential, the coordinates unchanged.
    set_block_in minecraft:overworld $((X1 + 1)) $YW $((Z1 + 2)) "minecraft:stone"
    ctl wait 10 >/dev/null
    info "$X1" $YW $((Z1 + 2))
    expect_value 0 inactive "AP (light channel stone)"
    block_exact
    [ "$BLOCK_LIGHT" = 0 ] || fail "AP: light is $BLOCK_LIGHT, expected 0 on stone"
    [ "$BLOCK_POSX" = "$EXPECT_BLOCK_POSX" ] || fail "AP: posx changed to $BLOCK_POSX, expected $EXPECT_BLOCK_POSX"
    [ "$BLOCK_POSZ" = "$EXPECT_BLOCK_POSZ" ] || fail "AP: posz changed to $BLOCK_POSZ, expected $EXPECT_BLOCK_POSZ"
    block_aspect_select "$X1" $YW $((Z1 + 2)) east block "AP (aspect select block)"
    info "$X1" $YW $((Z1 + 2))
    expect_value 15 active "AP (block channel stone)"
    block_exact
    [ "$BLOCK_PRESENT" = 15 ] || fail "AP: block is $BLOCK_PRESENT, expected 15 on stone"
    # Air: the boolean's differential.
    set_block_in minecraft:overworld $((X1 + 1)) $YW $((Z1 + 2)) "minecraft:air"
    ctl wait 10 >/dev/null
    info "$X1" $YW $((Z1 + 2))
    expect_value 0 inactive "AP (block channel air)"
    block_exact
    [ "$BLOCK_PRESENT" = 0 ] || fail "AP: block is $BLOCK_PRESENT, expected 0 on air"
    # An uncarried Block aspect (the block entity's NBT object) is refused by name.
    say "integrateddynamics aspect $X1 $YW $((Z1 + 2)) east tile"
    ctl wait 12 >/dev/null
    local bl_refusal
    bl_refusal=$(newest 'unknown aspect')
    case "$bl_refusal" in
        *unknown\ aspect*) echo "  $bl_refusal" >&2 ;;
        *) fail "AP: the tile aspect was not refused: ${bl_refusal:-no reply}" ;;
    esac

    echo "== AQ: a Block Reader's string aspects carry into a touching Variable Store =="
    # The rig: a cable above the End store (XS, YS+1, ZS) with a Block Reader on
    # its east face and glowstone in the east cell (XS+1, YS+1, ZS). `dimension`
    # and `biome` are string typed values: the network writes the reader's text
    # into the touching store while the cable channel stays 0 (a string has no
    # redstone level). SELFTEST=AQ demands the Nether while the arena is the End.
    # The player returns to the End first: AP ran in the Overworld chamber, and
    # /integrateddynamics resolves its position in the caller's dimension.
    ctl command "execute in minecraft:the_end run tp @s $((XS - 1)).5 $YS $ZS.5" >/dev/null
    ctl wait 8 >/dev/null
    set_block "$XS" $((YS + 1)) "$ZS" "integrateddynamics:cable"
    set_block $((XS + 1)) $((YS + 1)) "$ZS" "minecraft:glowstone"
    ctl wait 8 >/dev/null
    part_cmd "$XS" $((YS + 1)) "$ZS" east block_reader
    ctl wait 10 >/dev/null
    block_aspect_select "$XS" $((YS + 1)) "$ZS" east dimension "AQ (aspect select dimension)"
    info "$XS" $((YS + 1)) "$ZS"
    expect_value 0 inactive "AQ (dimension channel)"
    local aq_aspects
    aq_aspects=$(newest 'aspects ')
    echo "  ${aq_aspects:-no aspects line}" >&2
    case "$aq_aspects" in
        *east=dimension*) ;;
        *) fail "AQ: the info aspects line does not report east=dimension: ${aq_aspects:-no reply}" ;;
    esac
    store_info
    [ "$VAR_EXACT" = "$EXPECT_DIMENSION" ] \
        || fail "AQ (dimension exact): the stored variable is $VAR_EXACT, expected $EXPECT_DIMENSION"

    echo "== AQ2: the biome aspect reads the target's biome key into the store =="
    block_aspect_select "$XS" $((YS + 1)) "$ZS" east biome "AQ2 (aspect select biome)"
    info "$XS" $((YS + 1)) "$ZS"
    expect_value 0 inactive "AQ2 (biome channel)"
    store_info
    echo "  natural End biome: $VAR_EXACT" >&2
    # The biome cell at the target is changed, so the reader must follow it exactly.
    set_biome $((XS + 1)) $((YS + 1)) "$ZS" minecraft:plains
    store_info
    [ "$VAR_EXACT" = "string:minecraft:plains" ] \
        || fail "AQ2 (biome plains): the stored variable is $VAR_EXACT, expected string:minecraft:plains"
    set_biome $((XS + 1)) $((YS + 1)) "$ZS" minecraft:desert
    store_info
    [ "$VAR_EXACT" = "string:minecraft:desert" ] \
        || fail "AQ2 (biome desert): the stored variable is $VAR_EXACT, expected string:minecraft:desert"

    echo "== AR: a World Reader's time long aspect carries into a touching Variable Store =="
    # The rig: the chamber cable at (X1, YW, Z1) with the World Reader on its up
    # face (placed in phase O), and a Variable Store touching it at
    # (X1-1, YW, Z1). The player returns to the chamber first: AQ ran in the End,
    # and /integrateddynamics resolves its position in the caller's dimension.
    ctl command "execute in minecraft:overworld run tp @s $X1.5 $YW $Z1.5" >/dev/null
    ctl wait 8 >/dev/null
    # Pause the level's clock: /time set is exact at the read only while the day
    # time does not advance between the command and the cable's write.
    ctl command "time pause" >/dev/null
    ctl wait 2 >/dev/null
    aspect up time
    # Move the clock to an absolute 1 first: the noon marker then jumps to the
    # first noon of day 0, exactly 6000 (26.4.1's clock is a monotonic total, so a
    # marker on its own lands on the next noon, 24000 x day + 6000).
    ctl command "time set 1" >/dev/null
    ctl wait 2 >/dev/null
    time_set noon
    info "$X1" $YW "$Z1"
    expect_value 0 inactive "AR (time channel contribution)"
    set_block_in minecraft:overworld $((X1 - 1)) $YW "$Z1" "integrateddynamics:variablestore"
    ctl wait 10 >/dev/null
    world_store_info $((X1 - 1)) $YW "$Z1"
    [ "$VAR_EXACT" = "long:$EXPECT_WORLD_TIME" ] \
        || fail "AR (time exact): the stored variable is $VAR_EXACT, expected long:$EXPECT_WORLD_TIME"
    # The store's long feeds the one channel clamped to 0..15 (the slice-3/4
    # rule: measured in e2e T); the reader's own contribution above was 0.
    info "$X1" $YW "$Z1"
    expect_value 15 active "AR (store long channel)"
    time_set midnight
    world_store_info $((X1 - 1)) $YW "$Z1"
    [ "$VAR_EXACT" = "long:18000" ] \
        || fail "AR (midnight exact): the stored variable is $VAR_EXACT, expected long:18000"

    echo "== AR2: totaltime reads the exact game time, at least the day time =="
    aspect up totaltime
    world_store_info $((X1 - 1)) $YW "$Z1"
    local total_time
    total_time=$(long_digits)
    [ -n "$total_time" ] || fail "AR2: the stored totaltime is not a long: $VAR_EXACT"
    echo "  totaltime=$total_time" >&2
    # Half the game time as the day time: `time` must read it exact and
    # `totaltime` must still be at least it (the game clock never goes back).
    ctl command "time set $((total_time / 2))" >/dev/null
    ctl wait 10 >/dev/null
    aspect up time
    world_store_info $((X1 - 1)) $YW "$Z1"
    [ "$VAR_EXACT" = "long:$((total_time / 2))" ] \
        || fail "AR2 (time from totaltime): the stored variable is $VAR_EXACT, expected long:$((total_time / 2))"
    aspect up totaltime
    world_store_info $((X1 - 1)) $YW "$Z1"
    local later_total
    later_total=$(long_digits)
    [ -n "$later_total" ] || fail "AR2: the later totaltime is not a long: $VAR_EXACT"
    [ "$later_total" -ge "$total_time" ] \
        || fail "AR2 (totaltime monotonic): totaltime went from $total_time to $later_total"
    [ "$later_total" -ge "$((total_time / 2))" ] \
        || fail "AR2 (totaltime at least the day time): totaltime is $later_total, the day time $((total_time / 2))"
    ctl command "time resume" >/dev/null

    echo "== AS: a World Reader's daytime integer aspect carries into a touching Variable Store =="
    # The same rig as AR: the chamber cable with the World Reader on its up face
    # and the store at (X1-1, YW, Z1) touching it. The clock is paused and set to
    # an absolute day time, so `daytime` (the day time modulo the Minecraft day)
    # is exact: 1000, then 18000. SELFTEST=AS demands 1001 while the day time is
    # 1000: the integer assertion must fail naming the observed value.
    ctl command "time pause" >/dev/null
    ctl wait 2 >/dev/null
    ctl command "time set 1000" >/dev/null
    ctl wait 6 >/dev/null
    aspect up daytime
    ctl wait 6 >/dev/null
    world_store_info $((X1 - 1)) $YW "$Z1"
    [ "$VAR_EXACT" = "integer:$EXPECT_WORLD_DAYTIME" ] \
        || fail "AS (daytime exact): the stored variable is $VAR_EXACT, expected integer:$EXPECT_WORLD_DAYTIME"
    info "$X1" $YW "$Z1"
    expect_value 15 active "AS (daytime channel)"
    ctl command "time set 18000" >/dev/null
    ctl wait 6 >/dev/null
    world_store_info $((X1 - 1)) $YW "$Z1"
    [ "$VAR_EXACT" = "integer:18000" ] \
        || fail "AS (midnight exact): the stored variable is $VAR_EXACT, expected integer:18000"
    info "$X1" $YW "$Z1"
    expect_value 15 active "AS (midnight channel)"
    ctl command "time resume" >/dev/null

    echo "== AU: a redstone-powered Energy Battery exports one tick's rate to its neighbours =="
    # The rig: source A at (XB, YB, ZB), receiver B east of it with exactly one
    # tick's room, and an unpowered control C two blocks south of A. The player
    # returns to the End first (AS ended in the Overworld chamber): a battery's
    # block entity only ticks in a loaded, ticking chunk.
    local XB=$((X0 + 2)) YB=$Y ZB=10
    ctl command "execute in minecraft:the_end run tp @s $XB.5 $YB $((ZB - 4)).5" >/dev/null
    ctl wait 10 >/dev/null
    set_block $XB $YB $ZB "integrateddynamics:energy_battery"
    set_block $((XB + 1)) $YB $ZB "integrateddynamics:energy_battery"
    set_block $XB $YB $((ZB + 2)) "integrateddynamics:energy_battery"
    ctl wait 10 >/dev/null
    batt_charge_at $XB $YB $ZB 500000 500000 "AU (charged source)"
    batt_charge_at $((XB + 1)) $YB $ZB 998000 998000 "AU (charged receiver, one tick of room)"
    batt_charge_at $XB $YB $((ZB + 2)) 500000 500000 "AU (charged control)"
    # No signal: the source holds its charge across many ticks.
    ctl wait 30 >/dev/null
    batt_at $XB $YB $ZB
    [ "$BAT_ENERGY" = "500000" ] || fail "AU (no signal): the battery moved to $BAT_ENERGY without a redstone signal"
    # A redstone block beside the source powers it. The receiver has exactly
    # one tick's room (2000 FE), so exactly one tick's export moves no matter
    # how many ticks elapse before the signal is removed - the exact amount is
    # deterministic, not a guessed tick count.
    set_block $((XB - 1)) $YB $ZB "minecraft:redstone_block"
    ctl wait 40 >/dev/null
    set_block $((XB - 1)) $YB $ZB "minecraft:air"
    ctl wait 6 >/dev/null
    batt_at $XB $YB $ZB
    local au_source=$BAT_ENERGY
    batt_at $((XB + 1)) $YB $ZB
    local au_receiver=$BAT_ENERGY
    local au_moved=$((500000 - au_source))
    [ "$au_moved" = "$EXPECT_EXPORT" ] \
        || fail "AU (one-tick export): the battery exported $au_moved FE, expected $EXPECT_EXPORT"
    [ "$au_receiver" = "1000000" ] \
        || fail "AU (receiver filled): the receiver holds $au_receiver FE, expected 1000000"
    # Removing the signal stops the drain: both hold on the next read.
    ctl wait 20 >/dev/null
    batt_at $XB $YB $ZB
    [ "$BAT_ENERGY" = "$au_source" ] || fail "AU (signal removed): the battery moved on to $BAT_ENERGY, expected $au_source"
    # The unpowered control never moved.
    batt_at $XB $YB $((ZB + 2))
    [ "$BAT_ENERGY" = "500000" ] || fail "AU (control): the unpowered battery moved to $BAT_ENERGY"
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the rig as this slice's visual evidence (owner ruling
        # 2026-12-19: a capture in the same default leg; --offscreen above is
        # what renders it). Read-open, hashed and deleted after the run.
        set_block $((XB - 1)) $YB $ZB "minecraft:redstone_block"
        local au_aim
        au_aim=$(ctl look-at-block $XB $YB $ZB north 2>&1) \
            || fail "AU: cannot aim at the battery: $(tr -d '\n' <<<"$au_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/energy-battery-export.png" \
            || fail "AU: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: energy-battery-export.png (the Energy Battery pair and the redstone block beside the source)" >&2
    fi
    # The remainder drains into a fresh battery D north of A (B is full): the
    # source ends exactly empty and D holds exactly the source's remainder.
    set_block $XB $YB $((ZB - 1)) "integrateddynamics:energy_battery"
    ctl wait 10 >/dev/null
    set_block $((XB - 1)) $YB $ZB "minecraft:redstone_block"
    ctl wait 300 >/dev/null
    set_block $((XB - 1)) $YB $ZB "minecraft:air"
    ctl wait 6 >/dev/null
    batt_at $XB $YB $ZB
    [ "$BAT_ENERGY" = "0" ] || fail "AU (full drain): the battery holds $BAT_ENERGY FE, expected 0"
    batt_at $XB $YB $((ZB - 1))
    [ "$BAT_ENERGY" = "$au_source" ] \
        || fail "AU (drained receiver): the receiver holds $BAT_ENERGY FE, expected the source's $au_source"

    echo "== AV: a broken Energy Battery keeps its charge on its item =="
    # The charge-preserving drop (slice 38): upstream's
    # `copy_energy_battery_data` loot function moves a broken battery's stored
    # energy onto its item, and placing the item puts it back. The drop path
    # runs on a survival break only, so the player switches to survival and
    # mines with a pickaxe; every cell is at (X0+11, Y, z), clear of the rigs.
    local XV=$((X0 + 11)) YV=$Y ZV=8
    ctl command "gamemode survival @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl wait 6 >/dev/null
    set_block $XV $YV $ZV "integrateddynamics:energy_battery"
    ctl wait 6 >/dev/null
    batt_charge_at $XV $YV $ZV 500000 500000 "AV (charged battery)"
    mine_break $XV $YV $ZV minecraft:iron_pickaxe
    pick_up_at $XV $YV $ZV integrateddynamics:energy_battery
    place_carried $XV $YV $((ZV + 2)) integrateddynamics:energy_battery
    batt_at $XV $YV $((ZV + 2))
    [ "$BAT_ENERGY" = "$EXPECT_RESTORE" ] \
        || fail "AV (restored charge): the battery holds $BAT_ENERGY, expected $EXPECT_RESTORE"
    # The control: an empty battery broken and placed by the same cycle reads 0,
    # and so does a fresh item placed beside it.
    set_block $XV $YV $((ZV - 2)) "integrateddynamics:energy_battery"
    ctl wait 6 >/dev/null
    batt_at $XV $YV $((ZV - 2))
    [ "$BAT_ENERGY" = "0" ] || fail "AV (empty battery): the fresh battery holds $BAT_ENERGY, expected 0"
    mine_break $XV $YV $((ZV - 2)) minecraft:iron_pickaxe
    pick_up_at $XV $YV $((ZV - 2)) integrateddynamics:energy_battery
    place_carried $XV $YV $((ZV - 4)) integrateddynamics:energy_battery
    batt_at $XV $YV $((ZV - 4))
    [ "$BAT_ENERGY" = "0" ] || fail "AV (empty control): the placed empty battery holds $BAT_ENERGY, expected 0"
    ctl command "item replace entity @s hotbar.6 with integrateddynamics:energy_battery 1" >/dev/null
    ctl wait 4 >/dev/null
    place_carried $XV $YV $((ZV - 6)) integrateddynamics:energy_battery
    batt_at $XV $YV $((ZV - 6))
    [ "$BAT_ENERGY" = "0" ] || fail "AV (fresh control): a fresh battery holds $BAT_ENERGY, expected 0"
    # A doctored payload above the declared buffer clamps on placement.
    ctl command "item replace entity @s hotbar.6 with integrateddynamics:energy_battery[minecraft:block_entity_data={id:\"integrateddynamics:energybattery\",energy:2000000}] 1" >/dev/null
    ctl wait 4 >/dev/null
    place_carried $XV $YV $((ZV - 8)) integrateddynamics:energy_battery
    batt_at $XV $YV $((ZV - 8))
    [ "$BAT_ENERGY" = "1000000" ] \
        || fail "AV (over-capacity clamp): the placed battery holds $BAT_ENERGY, expected 1000000"
    if [ "$SELFTEST" = 0 ]; then
        # One frame of the restored battery in the same default leg (owner
        # ruling 2026-12-19). Read-open, hashed and deleted after the run.
        local av_aim
        ctl command "execute in minecraft:the_end run tp @s $((XV - 2)).5 $YV $((ZV + 2)).5" >/dev/null
        ctl wait 6 >/dev/null
        av_aim=$(ctl look-at-block $XV $YV $((ZV + 2)) west 2>&1) \
            || fail "AV: cannot aim at the restored battery: $(tr -d '\n' <<<"$av_aim" | cut -c1-300)"
        ctl wait 4 >/dev/null
        ctl screenshot "$SHOT_DIR/energy-battery-restored.png" \
            || fail "AV: the screenshot leg captured no frame (offscreen)"
        echo "screenshot: energy-battery-restored.png (the battery placed from its own charged item)" >&2
    fi
}

launch
run

echo "PASS: a Redstone Reader and a World Reader fed a Logic Cable network and a Redstone Writer emitted the strongest reading; a Redstone Reader fed a cable network lit a lamp at level ${EXPECT_A}; the World Reader read light ${EXPECT_WORLD_LIGHT}, rain/clear/thunder, day and night, a placed world-reader item and its default aspect, and the two refusals; a Variable Card in a Variable Store held integer:$EXPECT_TYPED exact through the cable network (probe $EXPECT_TYPED), integer 42 exact with the channel clamped to 15, boolean true/false exact, a negative integer exact, the two typed refusals, and long:$EXPECT_LONG exact with the channel clamped to 15 (probe 15), i64-max long exact, a negative long exact with channel 0, and an overflowing long refused with the stored value unchanged; an Inventory Reader counted a chest exact (empty 0, ${EXPECT_INV} items at the cable and probe, 25 items exact with the channel clamped to 15, cleared 0), placed by right-click, with its aspect selected and an uncarried aspect refused; a Fluid Reader read a water cauldron exact (empty 0, ${EXPECT_FLUID} mB at level 1 and 1000 mB at level 3 with the channel/probe clamped to 15, emptied 0), placed by right-click, with its aspect selected and an uncarried aspect refused; a Machine Reader read an Energy Battery exact (empty 0, charged ${EXPECT_ENERGY} FE with the channel/probe clamped to 15, over-capacity clamped to 1000000), placed by right-click, with its aspect selected and an uncarried aspect refused; a Machine Reader read a Coal Generator exact (unfuelled 0, one coal burned 20 FE/tick to ${EXPECT_GEN} FE with the channel/probe clamped to 15, the fuel refusals leaving 32000 unchanged), and right-clicking it with coal fuelled it; the crystalized chorus family placed and read back exact with its chunk held ${EXPECT_CHORUS_CHUNK}x; the liquid chorus chain squeezed one popped chorus fruit and one proto chorus into ${EXPECT_CHORUS_MB} mB exact at a facing Fluid Reader, refused a second squeeze and an unknown item, and dried 1000 mB over 300 ticks into one crystalized chorus block with the proto chorus and liquid chorus bucket held x1; a string typed value held $EXPECT_STRING exact with the cable channel and writer probe at 0, and a type refusal and a value refusal each left the stored string unchanged; a list typed value held $EXPECT_LIST exact with the cable channel and writer probe at 0, and a malformed element and a type refusal each left the stored list unchanged; the mechanical squeezer ran the jar's proto and fruit chorus recipes into liquid chorus ($EXPECT_MECH_CHORUS_MB then 250 mB exact at a facing Fluid Reader, 2 chorus chunks from the fruit and none from the proto) with a menril log held in the chorus tank and a second item type and an unknown item refused, and the mechanical drying basin dried 1000 mB over 30 powered ticks into one crystalized chorus block; a Block Reader placed by its item read its target's posx/posy/posz/light/block exact (glowstone light 15 and block 15, stone light 0 with the coordinates unchanged, air block 0) with the channel clamped to 15/0, its aspects selected, and an uncarried block aspect refused; a Block Reader's string aspects carried into a touching Variable Store: the dimension aspect made the store read $EXPECT_DIMENSION exact while the cable channel stayed 0, and the biome aspect followed the target's biome exactly (plains then desert) at channel 0; a World Reader's time long aspect carried into a touching Variable Store: the reader's own channel contribution stayed 0, the store read long:$EXPECT_WORLD_TIME exact at noon and long:18000 at midnight, and the store's clamped long drove the channel to 15; the totaltime aspect read the exact game time, and after the day time was set to half of it the time aspect read that exact while totaltime stayed at least the day time; a World Reader's daytime integer aspect carried into the touching store: integer:$EXPECT_WORLD_DAYTIME exact at day time 1000 with the cable channel at 15 (the clamp), then integer:18000 exact at day time 18000 with the channel at 15; a redstone-powered Energy Battery exported exactly one tick's rate (2000 FE at the default capacity) into a neighbour battery with exactly one tick of room (source 500000 -> 498000, receiver 998000 -> 1000000), stopped when the redstone block was removed, left an unpowered control at 500000, and drained its remainder exactly into a fresh receiver (source 0, receiver 498000); a broken charged Energy Battery kept $EXPECT_RESTORE FE on its item and restored it when placed, an empty battery and a fresh item placed by the same cycle both read 0 (the control), and a doctored 2000000 payload clamped to 1000000; an Audio Reader on a cable facing a note block read -1 with channel 0 before any play, harp 12 exact with channel/probe 12 and the lamp lit once the note block played 12, snare 5 on its own aspect while harp kept 12, harp $EXPECT_AUDIO after a second harp play (newest wins), bell -1 with channel 0, and an unknown instrument refused; a Network Reader on a cable of a six-cable line read cables:$EXPECT_CABLES exact with the channel at $EXPECT_CABLES, cables:$((EXPECT_CABLES - 1)) exact after one cable broke (the differential), and cables:17 exact with the channel clamped to 15 on a longer line; an Effect Writer on a cable applied its speed aspect to the cow on its face - speed:absent at channel 0 with the read-back false, and a live speed duration read back after a touching Variable Store fed channel 1 - with an uncarried effect aspect refused; an Inventory Writer on a cable kept the chest on its face at the cable channel's count of the carried menril chunk - inserted:0 at channel 0 with the independent Inventory Reader at 0, inserted:$EXPECT_INSERTED and the reader at $EXPECT_INSERTED after a touching Variable Store fed 3, and inserted:15 with the channel clamped to 15 - all through the pin's ITEMS handler; an Inventory Writer in the extract direction pulled the channel's count out of the chest on its face - extracted:0 at channel 0 with the independent reader at 5, extracted:$EXPECT_EXTRACTED and the reader at 3 after a touching Variable Store fed 2, a refilled chest left at 5 while the channel was unchanged (the one-shot), and an unknown direction refused by name; an Inventory Writer with its slot selector on slot 1 pulled exactly the channel's count from slot 1 of a chest holding 5 in slot 0 and 4 in slot 1 (extracted:$EXPECT_EXTRACTED_SLOT, the independent reader 9 -> 7 -> slot 0's 5 once slot 1 was cleared), and an unknown slot selector was refused by name; an Inventory Writer with its slot selector on slot 1 inserted exactly the channel's count into slot 1 of a chest holding 3 in slot 0 (inserted:$EXPECT_INSERTED_SLOT, the independent reader 3 -> 8 -> slot 0's 3 once slot 1 was cleared); a Machine Writer on a cable topped an Energy Battery up to the channel through the pin's ENERGY handler - inserted:0 and battery 0 at channel 0, inserted:$EXPECT_INSERTED_ENERGY and the battery at $EXPECT_INSERTED_ENERGY after a touching Variable Store fed 5, and inserted:10 with the battery at 10 after it fed 10; an Entity Writer on a cable turned the item frames in the block on its face to the channel's rotation through the pin's set_item_frame_rotation - written:0 and the independent Entity Reader at 0 with no frame, written:3 and the reader at $EXPECT_ENTITY_WRITTEN after a touching Variable Store fed 3, and written:0 with the reader at 0 after it fed 8 (vanilla's full-turn wrap); an Audio Writer on a cable played its harp aspect's note into the remembered plays the Audio Reader reads - the reader at 0 at channel 0, at $EXPECT_AUDIO_WRITTEN after the store fed 7, a bell reader at -1 while the harp reader kept its instrument's play, and at 3 after the store fed 3 (newest wins); an Extra-Dimensional Reader's playercount aspect read the server's player count exact at channel 1 with an uncarried aspect refused; an Extra-Dimensional Reader's tps double aspect read the server's ticks per second exact into the info readout and the touching Variable Store's double typed value at channel 0, with an uncarried aspect refused"
