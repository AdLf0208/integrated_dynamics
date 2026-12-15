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
#  S  an unported variable type (`string`) and a non-store position are refused.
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
#     cable face with the Machine Reader item places it; the `amount`
#     aspect is selected and an uncarried machine aspect (`caninsert`) is
#     refused.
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
#  Y  the menril chain minimum: a given crystalized menril chunk is held x1
#     (parsed from the inventory), a crystalized menril block placed there
#     reads back its bare state and breaks away, and an uncarried menril
#     block id (`menril_sapling`) is refused.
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
set -Eeuo pipefail
export LC_ALL=C
[ -z "${ID_DEBUG:-}" ] || set -x

SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/integrateddynamics
PIN_BIN=$CLONE/ports/_shared/bin/horizon-7ec3f5b
CTL=${CTL:-$PIN_BIN/horizon-ctl}
BIN_ROOT=${HORIZON_TARGET_DIR:-$PORT/target/horizon-cargo}
GAME=${GAME:-$BIN_ROOT/fast/horizon-client}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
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
EXPECT_CHUNK=${EXPECT_CHUNK:-1}
EXPECT_FLUID=${EXPECT_FLUID:-333}
EXPECT_RATIO_FLUID=${EXPECT_RATIO_FLUID:-0.333}
EXPECT_ENERGY=${EXPECT_ENERGY:-500000}
EXPECT_GEN=${EXPECT_GEN:-32000}
EXPECT_CAP_BATT=${EXPECT_CAP_BATT:-1000000}
EXPECT_CAP_GEN=${EXPECT_CAP_GEN:-32000}
EXPECT_EMPTY_IS=${EXPECT_EMPTY_IS:-15}
EXPECT_FULL_IS=${EXPECT_FULL_IS:-15}
EXPECT_RATIO_BATT=${EXPECT_RATIO_BATT:-0.5}
case "$SELFTEST" in
    1) EXPECT_WORLD_LIGHT=14 ;;   # the World Reader reads 15; H must fail
    A|a) EXPECT_A=14 ;;           # the Redstone Reader reads 15; A must fail
    T|t) EXPECT_TYPED=8 ;;        # the Variable Store holds 7; Q must fail
    L|l) EXPECT_LONG=2999999999 ;; # the Variable Store holds 3000000000; T must fail
    I|i) EXPECT_INV=8 ;;          # the chest holds 7 items; U must fail
    N|n) EXPECT_EMPTY_INV=14 ;;   # the empty chest's empty boolean is 15; U must fail
    M|m) EXPECT_CHUNK=2 ;;        # one chunk was given; Y must fail
    F|f) EXPECT_FLUID=334 ;;      # the cauldron holds 333 mB; V must fail
    G|g) EXPECT_RATIO_FLUID=0.334 ;; # level 1 reads fillratio 0.333; V's ratio check must fail
    E|e) EXPECT_ENERGY=500001 ;;  # the battery holds 500000 FE; W must fail
    C|c) EXPECT_GEN=32020 ;;      # one coal generates 32000 FE; X must fail
    K|k) EXPECT_CAP_BATT=1000001 ;; # the battery capacity is 1000000; W's capacity check must fail
    J|j) EXPECT_CAP_GEN=32001 ;;  # the generator capacity is 32000; X's capacity check must fail
    B|b) EXPECT_EMPTY_IS=14 ;;   # the empty battery's isempty channel is 15; W's boolean check must fail
    D|d) EXPECT_FULL_IS=14 ;;    # the full battery's isfull channel is 15; W's boolean check must fail
    R|r) EXPECT_RATIO_BATT=0.6 ;; # the battery at 500000 FE reads fillratio 0.5; W's ratio check must fail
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
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
# The newest chat line matching a pattern. `ctl messages` lists chat newest
# first, so `head -1` is the reply the command just produced; a `tail` would pick
# the oldest match in the window, i.e. setup noise from an earlier phase (the
# false-proof hazard the parity ruling names).
newest() { ctl messages 12 | jq -r '.chat[]' | grep -E "$1" | head -1 || true; }
fail() { echo "FAIL: $*" >&2; ctl logs --lines 60 >&2 || true; echo "FAIL: $*" >&2; exit 1; }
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
    "$CTL" --socket "$SOCK" launch --game "$GAME" --world "$WORLD" --seed 20261105 --creative \
        --headless --wait --resources "$RES" >/dev/null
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
store_exact() { # the exact typed string (`integer:7`) from the newest store reply
    VAR_LINE=$(newest ': variable ')
    VAR_EXACT=$(sed -n 's/.*: variable \([a-z]*:[^ ]*\).*/\1/p' <<<"${VAR_LINE:-}")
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
    say "integrateddynamics variable $XS $YS $ZS string hello"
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
    ctl command "execute in minecraft:the_end run tp @s $((XF - 2)).5 $Y -11.5" >/dev/null
    ctl wait 8 >/dev/null
    aim=$(ctl look-at-block $((XF - 1)) $((Y + 1)) -12 west 2>&1) \
        || fail "cannot aim at the third cable's west face: $(tr -d '\n' <<<"$aim" | cut -c1-300)"
    reply=$(ctl interact $((XF - 1)) $((Y + 1)) -12 west 2>&1) \
        || fail "ctl interact on the third cable's west face failed: $(tr -d '\n' <<<"$reply" | cut -c1-300)"
    ctl wait 8 >/dev/null
    say "integrateddynamics info $((XF - 1)) $((Y + 1)) -12"
    ctl wait 12 >/dev/null
    local flu_parts
    flu_parts=$(newest 'parts ')
    echo "  $flu_parts" >&2
    case "$flu_parts" in
        *west=fluid_reader*) ;;
        *) fail "the right click did not place the fluid reader on the west face: ${flu_parts:-no reply}" ;;
    esac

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
    machine_aspect_select $((XE - 1)) $YE $ZE east amount "W (amount reselected after booleans)"
    info $((XE - 1)) $YE $ZE
    expect_value 15 active "W (amount after booleans channel)"
    ene_exact
    expect_ene 1000000 "W (amount exact after booleans)"
    local ene_refusal
    say "integrateddynamics aspect $((XE - 1)) $YE $ZE east caninsert"
    ctl wait 12 >/dev/null
    ene_refusal=$(newest 'unknown aspect')
    case "$ene_refusal" in
        *unknown\ aspect*) echo "  $ene_refusal" >&2 ;;
        *) fail "W: the caninsert aspect was not refused: ${ene_refusal:-no reply}" ;;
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
    set_block $((XG + 4)) $Y $ZG "integrateddynamics:menril_sapling"
    ctl wait 8 >/dev/null
    local unknown_reply
    unknown_reply=$(newest 'Unknown block type')
    echo "  ${unknown_reply:-no refusal reply}" >&2
    case "$unknown_reply" in
        *"Unknown block type"*) ;;
        *) fail "Y: an uncarried menril block id was not refused: ${unknown_reply:-no reply}" ;;
    esac

    echo "== slice 2: the World Reader, in a roofed Overworld chamber =="
    world_arena
    world_scene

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

    echo "== O: right-clicking a cable face with the World Reader places it =="
    set_block_in minecraft:overworld "$X1" $YW $((Z1 + 3)) "integrateddynamics:cable"
    ctl command "item replace entity @s hotbar.0 with integrateddynamics:part_world_reader 2" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl command "tp @s $((X1 - 1)).5 $Y $((Z1 + 3)).5" >/dev/null
    ctl wait 8 >/dev/null
    aim=$(ctl look-at-block "$X1" $YW $((Z1 + 3)) west 2>&1) \
        || fail "cannot aim at the second cable's west face: $(tr -d '\n' <<<"$aim" | cut -c1-300)"
    reply=$(ctl interact "$X1" $YW $((Z1 + 3)) west 2>&1) \
        || fail "ctl interact on the second cable's west face failed: $(tr -d '\n' <<<"$reply" | cut -c1-300)"
    ctl wait 8 >/dev/null
    say "integrateddynamics info $X1 $YW $((Z1 + 3))"
    ctl wait 12 >/dev/null
    parts=$(newest 'parts ')
    echo "  $parts" >&2
    case "$parts" in
        *west=world_reader*) ;;
        *) fail "the right click did not place the world reader on the west face: ${parts:-no reply}" ;;
    esac
    local aspect_line
    aspect_line=$(newest 'aspects ')
    echo "  ${aspect_line:-no aspects line}" >&2
    case "$aspect_line" in
        *west=light*) ;;
        *) fail "a placed world reader did not report its default light aspect: ${aspect_line:-no reply}" ;;
    esac

    echo "== P: an unknown aspect and a face without a World Reader are refused =="
    say "integrateddynamics aspect $X1 $YW $((Z1 + 3)) west teleport"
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
}

launch
run

echo "PASS: a Redstone Reader and a World Reader fed a Logic Cable network and a Redstone Writer emitted the strongest reading; a Redstone Reader fed a cable network lit a lamp at level ${EXPECT_A}; the World Reader read light ${EXPECT_WORLD_LIGHT}, rain/clear/thunder, day and night, a placed world-reader item and its default aspect, and the two refusals; a Variable Card in a Variable Store held integer:$EXPECT_TYPED exact through the cable network (probe $EXPECT_TYPED), integer 42 exact with the channel clamped to 15, boolean true/false exact, a negative integer exact, the two typed refusals, and long:$EXPECT_LONG exact with the channel clamped to 15 (probe 15), i64-max long exact, a negative long exact with channel 0, and an overflowing long refused with the stored value unchanged; an Inventory Reader counted a chest exact (empty 0, ${EXPECT_INV} items at the cable and probe, 25 items exact with the channel clamped to 15, cleared 0), placed by right-click, with its aspect selected and an uncarried aspect refused; a Fluid Reader read a water cauldron exact (empty 0, ${EXPECT_FLUID} mB at level 1 and 1000 mB at level 3 with the channel/probe clamped to 15, emptied 0), placed by right-click, with its aspect selected and an uncarried aspect refused; a Machine Reader read an Energy Battery exact (empty 0, charged ${EXPECT_ENERGY} FE with the channel/probe clamped to 15, over-capacity clamped to 1000000), placed by right-click, with its aspect selected and an uncarried aspect refused; a Machine Reader read a Coal Generator exact (unfuelled 0, one coal burned 20 FE/tick to ${EXPECT_GEN} FE with the channel/probe clamped to 15, the fuel refusals leaving 32000 unchanged), and right-clicking it with coal fuelled it"
