// Game-side glue for Integrated Dynamics slice 1.
//
// Upstream a Logic Cable is a multipart block entity: each of its six faces can
// hold one part, and every part's aspect reads or writes a value on the network.
// This slice keeps the six parts as the cable's `part_<face>` state properties
// (so the model can show them and they persist without a block-entity write),
// keeps the network channel value in the cable's saved compound, and after the
// level's tick recomputes every connected network from the cables that ticked
// this tick: the channel is the strongest Redstone Reader input, and every
// Redstone Writer on the network emits it from its own face.
//
// A block entity's own tick only queues the cable; the writes happen at
// `level_tick_post`, where a block entity is back in the world. The channel is
// recomputed once per level tick: a handful of cables makes the full network
// walk cheaper than tracking a dirty graph across ticks.
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use mod_api::{
    BlockChangedEvent, BlockEntityEvent, BlockEntityTickEvent, BlockKey, BlockSignalEvent,
    BlockState, Command, CommandArgumentValue, CommandInvocation, Compound, Direction, ENERGY,
    FLUIDS, Flow, Host, HostTransaction, ITEMS, Identifier, InteractionResult, IsSignalSourceEvent,
    ItemKey, ItemPlace, ItemResource, LevelHost, LevelRef, LevelSide, LightLayer, ModEnergyBuffer,
    NeighbourUpdate, RegisterCommandsEvent, Registrar, RunModCommandEvent, ServerHost, Tag, Text,
    UseItemOnEvent,
};

use crate::runtime::{
    BATTERY_CAPACITY, COAL_BURN_TICKS, CoalGenerator, FACE_COUNT, FACE_NAMES, FluidAspect,
    GENERATOR_CAPACITY, GENERATOR_FE_PER_TICK, InventoryAspect, MachineAspect, Part, PartSlots,
    Pos, TypedValue, WorldAspect, WorldView, battery_energy_per_tick, channel_value,
    collect_network, face_of_normal, fluid_fill_ratio, fluid_reading, fluid_redstone_level,
    inventory_fill_ratio, inventory_reading, inventory_redstone_level, is_signal_source,
    machine_fill_ratio, machine_reading, machine_redstone_level, neighbours, signal_for_face,
    status_for, world_reading,
};
use crate::{BATTERY, CABLE, CARD, GENERATOR, STORE};

/// The cable block entity's saved channel value.
const VALUE_TAG: &str = "value";
/// A Variable Store's saved typed value: its type name (`integer`/`boolean`/
/// `long`) and the exact value (`var_int`/`var_long` as a long tag, `var_bool`
/// as a byte). The kind tag selects the payload; a kind switch leaves the old
/// payload tag in the merged compound, unread.
const VAR_KIND_TAG: &str = "var_kind";
const VAR_INT_TAG: &str = "var_int";
const VAR_BOOL_TAG: &str = "var_bool";
const VAR_LONG_TAG: &str = "var_long";
/// A declared buffer's saved amount, under the pin buffer's own key: the int
/// `energy` in the block entity's saved compound is where `SimpleEnergyHandler`
/// (and the pin's `ENERGY` capability) keeps the charge, so the Energy Battery
/// and Coal Generator info readouts and the capability read the same value.
const ENERGY_TAG: &str = "energy";
/// A Coal Generator's saved fuel slot and burn progress (`currentlyBurning` /
/// `currentlyBurningMax` upstream), as ints.
const GENERATOR_FUEL_TAG: &str = "fuel";
const GENERATOR_BURNING_TAG: &str = "burning";
const GENERATOR_BURNING_MAX_TAG: &str = "burning_max";
/// The one fuel this slice carries (upstream's fuel slot takes any smelting
/// fuel; charcoal, wood and the lava bucket's remainder are not carried).
const COAL_ITEM: &str = "minecraft:coal";
/// A safety cap on one network's cable count (upstream has no limit; a runaway
/// build must not stall the level tick).
const MAX_NETWORK: usize = 1024;

/// The cable cells one level tick may touch across every network it rebuilds: four full
/// `MAX_NETWORK` walks. A larger queue waits for the next tick instead of re-walking one giant
/// network from every queued cable in the same tick.
const MAX_CELLS_PER_TICK: usize = 4 * MAX_NETWORK;

/// The per-level-tick cell budget. A take is all-or-nothing, so a network is never partly
/// processed and the next tick starts it from a complete walk.
struct Budget {
    left: usize,
}

impl Budget {
    fn new(cells: usize) -> Self {
        Self { left: cells }
    }

    /// What is left of the budget (the tests read it; production only takes).
    #[cfg(test)]
    fn left(&self) -> usize {
        self.left
    }

    /// Takes `cells` from the budget; false (leaving it unchanged) when they do not fit.
    fn take(&mut self, cells: usize) -> bool {
        if cells > self.left {
            return false;
        }
        self.left -= cells;
        true
    }
}

/// Whether a stored cable position belongs to the chunk that just unloaded. Chunk coordinates
/// use floor division, so `-1` is in chunk `-1`, not chunk `0`.
fn in_chunk(pos: Pos, chunk: [i32; 2]) -> bool {
    pos[0].div_euclid(16) == chunk[0] && pos[2].div_euclid(16) == chunk[1]
}

/// What the mod keeps between calls. A Part is a separate object and a hook's
/// `host` is the game, so the cable's cross-call state lives here.
#[derive(Default)]
struct State {
    /// Cables whose block entity ticked this tick, recomputed at the level
    /// tick's end, by dimension name (`minecraft:overworld`).
    queued: HashSet<(&'static str, Pos)>,
    /// Coal Generators whose block entity ticked this tick, burned at the level
    /// tick's end (before the cables recompute, so a facing Machine Reader
    /// sees this tick's generation), by dimension name.
    generators: HashSet<(&'static str, Pos)>,
    /// The channel value each cable last answered, for `block_signal`: that hook
    /// is asked very often and must not read the world, so it reads this
    /// instead. The saved compound stays the truth a reload restores from.
    values: HashMap<(&'static str, Pos), u8>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Run one short call against the cable state, creating it on first use.
fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut guard = STATE
        .lock()
        .expect("the cable state lock is held for one short call");
    f(guard.get_or_insert_with(State::default))
}

/// A cable state, by its block and local ordinal.
type StateKey = (BlockKey, u16);
/// The parts each cable state carries; `None` for a state that is not a cable.
type PartsCache = HashMap<StateKey, Option<PartSlots>>;

/// Each cable state's parts, computed once: a state's properties never change,
/// so one parse per state is enough.
static PARTS: Mutex<Option<PartsCache>> = Mutex::new(None);

/// Run one short call against the state cache, creating it on first use.
fn with_parts<R>(f: impl FnOnce(&mut PartsCache) -> R) -> R {
    let mut guard = PARTS
        .lock()
        .expect("the cable state cache lock is held for one short call");
    f(guard.get_or_insert_with(HashMap::new))
}

fn parts_cached(state: BlockState) -> Option<Option<PartSlots>> {
    with_parts(|cache| cache.get(&(state.block(), state.ordinal())).copied())
}

fn parts_remember(state: BlockState, parts: Option<PartSlots>) -> Option<PartSlots> {
    with_parts(|cache| cache.insert((state.block(), state.ordinal()), parts));
    parts
}

/// The six parts a state carries, read through a host's state table.
fn parts_of_state(host: &dyn Host, state: BlockState) -> Option<PartSlots> {
    if let Some(cached) = parts_cached(state) {
        return cached;
    }
    let parts = host
        .block_state_string(state)
        .as_deref()
        .and_then(parts_from_state_string);
    parts_remember(state, parts)
}

/// The same, through a level's read-only host (the block-signal hooks, which are
/// given no writable host).
fn parts_in_level(level: &dyn LevelHost, state: BlockState) -> Option<PartSlots> {
    if let Some(cached) = parts_cached(state) {
        return cached;
    }
    let parts = level
        .state_string(state)
        .as_deref()
        .and_then(parts_from_state_string);
    parts_remember(state, parts)
}

/// The six parts in a serialized state, `/setblock`'s form:
/// `integrateddynamics:cable[part_down=none,…,status=active]`. `None` for any
/// other block, a state without its six part properties, or an unknown value.
fn parts_from_state_string(text: &str) -> Option<PartSlots> {
    let (name, rest) = text.split_once('[')?;
    if name != CABLE {
        return None;
    }
    let properties = rest.strip_suffix(']')?;
    let mut parts = PartSlots::new();
    let mut seen = 0;
    for entry in properties.split(',') {
        let (key, value) = entry.split_once('=')?;
        let Some(name) = key.strip_prefix("part_") else {
            continue;
        };
        let face = FACE_NAMES.iter().position(|known| *known == name)?;
        parts = parts.with(face, Part::from_name(value)?);
        seen += 1;
    }
    (seen == FACE_COUNT).then_some(parts)
}

/// The parts of the cable at `pos`, or `None` for another block.
fn parts_at(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<PartSlots> {
    let state = level.block_state(host, pos)?;
    parts_of_state(host, state)
}

/// Whether the block at `pos` is a Logic Cable.
fn is_cable(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == CABLE)
}

/// Whether the block at `pos` is a Variable Store.
fn is_store(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == STORE)
}

/// The typed value a Variable Store at `pos` holds, read from its saved
/// compound; `None` when it holds none (or a type this slice does not carry).
fn typed_at(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<TypedValue> {
    let entity = host.block_entity(level, pos)?;
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(VAR_KIND_TAG) {
        Some(Tag::String(kind)) if kind.to_string_lossy() == "integer" => {
            match data.get(VAR_INT_TAG) {
                Some(Tag::Long(value)) => Some(TypedValue::Integer(*value)),
                Some(Tag::Int(value)) => Some(TypedValue::Integer(i64::from(*value))),
                _ => None,
            }
        }
        Some(Tag::String(kind)) if kind.to_string_lossy() == "boolean" => {
            match data.get(VAR_BOOL_TAG) {
                Some(Tag::Byte(value)) => Some(TypedValue::Boolean(*value != 0)),
                _ => None,
            }
        }
        Some(Tag::String(kind)) if kind.to_string_lossy() == "long" => {
            match data.get(VAR_LONG_TAG) {
                Some(Tag::Long(value)) => Some(TypedValue::Long(*value)),
                Some(Tag::Int(value)) => Some(TypedValue::Long(i64::from(*value))),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Save a typed value into a Variable Store's block entity; false when the
/// store has no block entity or the write is refused.
fn set_typed_value(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    value: TypedValue,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Tag::Compound(entity.data(host).unwrap_or_default());
    let Tag::Compound(entries) = &mut data else {
        return false;
    };
    entries.insert(VAR_KIND_TAG.into(), Tag::String(value.type_name().into()));
    match value {
        TypedValue::Integer(number) => {
            entries.insert(VAR_INT_TAG.into(), Tag::Long(number));
        }
        TypedValue::Boolean(flag) => {
            entries.insert(VAR_BOOL_TAG.into(), Tag::Byte(i8::from(flag)));
        }
        TypedValue::Long(number) => {
            entries.insert(VAR_LONG_TAG.into(), Tag::Long(number));
        }
    }
    let Tag::Compound(entries) = data else {
        return false;
    };
    entity.merge_data(host, entries).unwrap_or(false)
}

/// The part property of `face` (`part_down` … `part_east`).
fn face_property(face: usize) -> String {
    format!("part_{}", FACE_NAMES[face])
}

/// The block-entity key a World Reader's face saves its aspect under
/// (`aspect_down` … `aspect_east`).
fn aspect_tag(face: usize) -> String {
    format!("aspect_{}", FACE_NAMES[face])
}

/// The aspect of the World Reader on `face` of the cable at `pos`. A part placed
/// without one (the screen that selects an aspect is a gap) reads the light
/// level, so the key holds [`WorldAspect::Light`]'s name or is absent; `none`
/// resets a face, and an unknown name reads the default rather than failing.
fn world_aspect(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> WorldAspect {
    let Some(entity) = host.block_entity(level, pos) else {
        return WorldAspect::Light;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => {
            WorldAspect::from_name(&name.to_string_lossy()).unwrap_or(WorldAspect::Light)
        }
        _ => WorldAspect::Light,
    }
}

/// Save a World Reader's aspect on a cable face; false when the cable has no
/// block entity or the write is refused. Never called during the block entity's
/// own tick, so the write survives.
fn set_aspect(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    name: &str,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Tag::Compound(entity.data(host).unwrap_or_default());
    let Tag::Compound(entries) = &mut data else {
        return false;
    };
    entries.insert(aspect_tag(face).as_str().into(), Tag::String(name.into()));
    let Tag::Compound(entries) = data else {
        return false;
    };
    entity.merge_data(host, entries).unwrap_or(false)
}

/// What a World Reader samples from the level this tick: the light at the block
/// it faces (`getMaxLocalRawBrightness`: the brighter of the block light and the
/// sky light less the level's darkening, where the sky is 0 in the Nether, the
/// End and underground), the weather, and vanilla's `Level.isDay`
/// (`!hasFixedTime && skyDarken < 4`).
fn world_view(host: &dyn Host, level: LevelRef, target: Pos) -> WorldView {
    let darken = level.get_sky_darken(host).unwrap_or(0).clamp(0, 15);
    let block = level
        .brightness(host, LightLayer::Block, target)
        .unwrap_or(0);
    let sky = level.brightness(host, LightLayer::Sky, target).unwrap_or(0);
    let fixed_time = level
        .dimension_type(host)
        .is_some_and(|kind| kind.has_fixed_time);
    WorldView {
        light: block.max(sky - darken).clamp(0, 15) as u8,
        raining: level.is_raining(host).unwrap_or(false),
        thundering: level.is_thundering(host).unwrap_or(false),
        day: !fixed_time && darken < 4,
    }
}

/// The aspect of the Inventory Reader on `face` of the cable at `pos`: the
/// saved `aspect_<face>` name, or [`InventoryAspect::Count`] when a part was
/// placed without one (the part screen is a gap) or an unknown name was saved.
fn inventory_aspect(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> InventoryAspect {
    let Some(entity) = host.block_entity(level, pos) else {
        return InventoryAspect::Count;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => {
            InventoryAspect::from_name(&name.to_string_lossy()).unwrap_or(InventoryAspect::Count)
        }
        _ => InventoryAspect::Count,
    }
}

/// The per-slot stack counts of the container at `target`, reached through
/// `side` (the target's face toward the cable): upstream's inventory aspects
/// read the `Capabilities.ItemHandler.BLOCK` of the target block on the part's
/// side, and the pin answers the same slots through its `ITEMS` capability
/// handler for the block (the game's own handler over `container_size` /
/// `container_stack`). An empty slot — or no supported container there at
/// all — contributes 0, as upstream's null inventory reads count 0.
fn inventory_counts(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: Pos,
    side: Direction,
) -> Vec<u32> {
    let Some(handler) = level.capability(&mut *host, &ITEMS, target, Some(side)) else {
        return Vec::new();
    };
    let size = handler.size(&mut *host);
    (0..size)
        .map(|slot| handler.amount(&mut *host, slot))
        .collect()
}

/// The aspect of the Fluid Reader on `face` of the cable at `pos`: the saved
/// `aspect_<face>` name, or [`FluidAspect::Amount`] when a part was placed
/// without one (the part screen is a gap) or an unknown name was saved.
fn fluid_aspect(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> FluidAspect {
    let Some(entity) = host.block_entity(level, pos) else {
        return FluidAspect::Amount;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => {
            FluidAspect::from_name(&name.to_string_lossy()).unwrap_or(FluidAspect::Amount)
        }
        _ => FluidAspect::Amount,
    }
}

/// The per-tank (amount, capacity) pairs of the tank at `target`, reached
/// through `side` (the target's face toward the cable): upstream's fluid
/// aspects read the `Capabilities.FluidHandler.BLOCK` of the target block on
/// the part's side, and the pin answers the same tanks through its `FLUIDS`
/// capability handler for the block (a mod block's tanks by side, a
/// cauldron's one tank by position - water in thirds of a bucket). The pin's
/// capacity read is resource-relative (`capacity(index, &resource)`), so a
/// tank holding fluid answers its capacity for that fluid and an empty tank,
/// which has no resource to ask with, reads capacity 0 here (the gate log's
/// stated scope; upstream's resource-independent read would give the
/// declared maximum). An absent handler contributes no tanks, so readings
/// are 0, as upstream's empty handler reads.
fn fluid_tanks(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: Pos,
    side: Direction,
) -> Vec<(u32, u32)> {
    let Some(handler) = level.capability(&mut *host, &FLUIDS, target, Some(side)) else {
        return Vec::new();
    };
    let size = handler.size(&mut *host);
    (0..size)
        .map(|tank| {
            let amount = handler.amount(&mut *host, tank);
            let capacity = handler
                .resource(&mut *host, tank)
                .map_or(0, |resource| handler.capacity(&mut *host, tank, &resource));
            (amount, capacity)
        })
        .collect()
}

/// The aspect of the Machine Reader on `face` of the cable at `pos`: the saved
/// `aspect_<face>` name, or [`MachineAspect::Amount`] when a part was placed
/// without one (the part screen is a gap) or an unknown name was saved.
fn machine_aspect(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> MachineAspect {
    let Some(entity) = host.block_entity(level, pos) else {
        return MachineAspect::Amount;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => {
            MachineAspect::from_name(&name.to_string_lossy()).unwrap_or(MachineAspect::Amount)
        }
        _ => MachineAspect::Amount,
    }
}

/// The stored energy and declared capacity of the block at `target`, reached
/// through `side` (the target's face toward the cable): upstream's machine
/// energy aspects read `Capabilities.EnergyStorage.BLOCK` of the target on
/// the part's side (`EnergyHelpers.getEnergyStorage`), and the pin answers
/// the same storage through its `ENERGY` capability handler for the block (a
/// mod block entity's declared buffer - the Energy Battery machine below):
/// `amount` is its stored FE, `capacity` its declared maximum. No storage
/// there, or a side the buffer refuses, contributes (0, 0), as upstream's
/// null storage reads amount and capacity 0.
fn energy_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: Pos,
    side: Direction,
) -> (u32, u32) {
    let Some(handler) = level.capability(&mut *host, &ENERGY, target, Some(side)) else {
        return (0, 0);
    };
    (handler.amount(&mut *host), handler.capacity(&mut *host))
}

/// Whether the block at `pos` is an Energy Battery.
fn is_battery(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == BATTERY)
}

/// The charge an Energy Battery at `pos` holds, read from its saved compound
/// (the pin buffer's `energy` int); 0 when it holds none.
fn battery_energy_at(host: &dyn Host, level: LevelRef, pos: Pos) -> u32 {
    let Some(entity) = host.block_entity(level, pos) else {
        return 0;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(ENERGY_TAG) {
        Some(Tag::Int(value)) => (*value).max(0) as u32,
        _ => 0,
    }
}

/// The Energy Battery's declared energy buffer (upstream's storage): the
/// default 1,000,000 FE capacity, a fill limited only by the room left
/// (upstream's `receiveEnergy` has no per-call cap beyond capacity, so one
/// call may take the whole capacity), a drain limited to the per-tick rate
/// (`battery_energy_per_tick`), and every face both ways (upstream's
/// `canReceive`/`canExtract` are true on all sides).
pub(crate) fn declare_battery_energy(r: &mut dyn Registrar, block: &BlockKey) {
    r.block_energy(
        block,
        ModEnergyBuffer {
            capacity: BATTERY_CAPACITY,
            max_insert: BATTERY_CAPACITY,
            max_extract: battery_energy_per_tick(BATTERY_CAPACITY),
            insert_faces: [true; 6],
            extract_faces: [true; 6],
        },
    );
}

/// Whether the block at `pos` is a Coal Generator.
fn is_generator(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == GENERATOR)
}

/// The Coal Generator at `pos` as saved in its block entity (its `energy`
/// buffer amount, fuel slot and burn progress; see `runtime::CoalGenerator`).
fn generator_at(host: &dyn Host, level: LevelRef, pos: Pos) -> CoalGenerator {
    let Some(entity) = host.block_entity(level, pos) else {
        return CoalGenerator::default();
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    let int_at = |tag: &str| match data.get(tag) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    CoalGenerator::load(
        int_at(ENERGY_TAG),
        int_at(GENERATOR_FUEL_TAG),
        int_at(GENERATOR_BURNING_TAG),
        int_at(GENERATOR_BURNING_MAX_TAG),
    )
}

/// Save a Coal Generator's state into its block entity; false when it has no
/// block entity or the write is refused. Never called during the block
/// entity's own tick, so the write survives.
fn set_generator(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    generator: CoalGenerator,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Tag::Compound(entity.data(host).unwrap_or_default());
    let Tag::Compound(entries) = &mut data else {
        return false;
    };
    entries.insert(ENERGY_TAG.into(), Tag::Int(generator.energy()));
    entries.insert(GENERATOR_FUEL_TAG.into(), Tag::Int(generator.fuel()));
    entries.insert(GENERATOR_BURNING_TAG.into(), Tag::Int(generator.burning()));
    entries.insert(
        GENERATOR_BURNING_MAX_TAG.into(),
        Tag::Int(generator.burning_max()),
    );
    let Tag::Compound(entries) = data else {
        return false;
    };
    entity.merge_data(host, entries).unwrap_or(false)
}

/// The Coal Generator's declared energy buffer: upstream's generator stores
/// no energy and pushes 20 FE/tick out (`receiveEnergy`/`extractEnergy` 0,
/// `canReceive`/`canExtract` false, stored and capacity 0); this slice's
/// buffer instead accumulates the generated FE for a facing Machine Reader
/// (see `runtime::GENERATOR_CAPACITY`). No face takes an insert (nothing may
/// fill it), every face answers the amount and may drain at most one tick's
/// generation per call — upstream's rate.
pub(crate) fn declare_generator_energy(r: &mut dyn Registrar, block: &BlockKey) {
    r.block_energy(
        block,
        ModEnergyBuffer {
            capacity: GENERATOR_CAPACITY,
            max_insert: 0,
            max_extract: GENERATOR_FE_PER_TICK,
            insert_faces: [false; 6],
            extract_faces: [true; 6],
        },
    );
}

/// Coal's smelting burn duration in ticks, resolved from the pin's fuel
/// values (`item_burn_time`, the counterpart of upstream's
/// `getBurnTime(SMELTING)`); the vanilla 1600 when the resolution answers
/// nothing (see `runtime::COAL_BURN_TICKS`).
fn coal_burn_ticks(host: &dyn Host) -> i32 {
    let key: Option<ItemKey> = Identifier::parse(COAL_ITEM)
        .ok()
        .and_then(|id| host.item_key(&id));
    key.and_then(|key| host.item_burn_time(key))
        .filter(|ticks| *ticks > 0)
        .unwrap_or(COAL_BURN_TICKS)
}

/// A Coal Generator's readout, as `info` and the fuel command report it.
fn generator_line(pos: Pos, generator: CoalGenerator) -> String {
    let [x, y, z] = pos;
    format!(
        "Coal Generator at {x},{y},{z}: energy {} fuel {} burning {}/{}",
        generator.energy(),
        generator.fuel(),
        generator.burning(),
        generator.burning_max(),
    )
}

/// The block-entity key a Machine Reader on `face` is saved under
/// (`machine_down` … `machine_east`, a byte). Slice 7 keeps the Machine
/// Reader in the cable's saved compound instead of a seventh `part_<face>`
/// state value: seven values on six faces is 117,649 states, over the pin's
/// 65,536-state block limit (the slice-6 census; see `notes.md`).
fn machine_tag(face: usize) -> String {
    format!("machine_{}", FACE_NAMES[face])
}

/// Whether the cable at `pos` carries a Machine Reader on `face` (its saved
/// `machine_<face>` byte; see [`machine_tag`]).
fn machine_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    matches!(data.get(&machine_tag(face)), Some(Tag::Byte(value)) if *value != 0)
}

/// The cable's parts with its saved Machine Readers overlaid: a face the
/// state leaves `none` but the block entity marks `machine_<face>` carries a
/// Machine Reader (slice 7's encoding). A state part on the face wins, so a
/// `/setblock` part over a saved flag reads as the state says.
fn with_machine_parts(host: &dyn Host, level: LevelRef, pos: Pos, parts: PartSlots) -> PartSlots {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        if effective.get(face) == Some(Part::None) && machine_on_face(host, level, pos, face) {
            effective = effective.with(face, Part::MachineReader);
        }
    }
    effective
}

/// The parts of the cable at `pos` including its saved Machine Readers, or
/// `None` for another block.
fn parts_effective_at(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<PartSlots> {
    parts_at(host, level, pos).map(|parts| with_machine_parts(host, level, pos, parts))
}

/// Save (or clear) the Machine Reader flag on a cable face; false when the
/// cable has no block entity or the write is refused. Never called during
/// the block entity's own tick, so the write survives.
fn set_machine_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Tag::Compound(entity.data(host).unwrap_or_default());
    let Tag::Compound(entries) = &mut data else {
        return false;
    };
    entries.insert(machine_tag(face).as_str().into(), Tag::Byte(i8::from(on)));
    let Tag::Compound(entries) = data else {
        return false;
    };
    entity.merge_data(host, entries).unwrap_or(false)
}

/// A placed cable gets a block entity for its channel value
/// (`EntityBlock.newBlockEntity`).
pub(crate) fn on_block_entity(
    _level: LevelSide,
    event: &mut BlockEntityEvent<'_>,
) -> Option<Compound> {
    (event.block == CABLE).then(Compound::new)
}

/// A placed Variable Store gets a block entity for its typed value.
pub(crate) fn on_store_block_entity(
    _level: LevelSide,
    event: &mut BlockEntityEvent<'_>,
) -> Option<Compound> {
    (event.block == STORE).then(Compound::new)
}

/// A placed Energy Battery gets a block entity for its saved `energy` amount
/// (the declared buffer's storage; see [`declare_battery_energy`]).
pub(crate) fn on_battery_block_entity(
    _level: LevelSide,
    event: &mut BlockEntityEvent<'_>,
) -> Option<Compound> {
    (event.block == BATTERY).then(Compound::new)
}

/// A placed Coal Generator gets a block entity for its buffer, fuel slot and
/// burn progress.
pub(crate) fn on_generator_block_entity(
    _level: LevelSide,
    event: &mut BlockEntityEvent<'_>,
) -> Option<Compound> {
    (event.block == GENERATOR).then(Compound::new)
}

/// One generator tick: queue it for the level tick's end, where the burn runs
/// (the tick itself writes nothing, as the cable's does).
pub(crate) fn on_generator_block_entity_tick(
    host: &mut dyn ServerHost,
    event: &mut BlockEntityTickEvent<'_>,
) {
    let dimension = host.dimension();
    with_state(|state| state.generators.insert((dimension, event.pos)));
}

/// Clicking a Coal Generator with coal puts one coal in its fuel slot
/// (upstream's fuel-only GUI slot; the screen is gap 3, so the click is the
/// player path and `/integrateddynamics fuel` the harness one). A full slot
/// refuses the coal; the coal is consumed outside creative, as a part item is.
pub(crate) fn on_generator_use_item_on(
    host: &mut dyn ServerHost,
    event: &mut UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    let click = event.click;
    let stack = click.stack?;
    if stack.item().id(host) != COAL_ITEM {
        return None;
    }
    if click.dimension.key().id() != host.dimension() {
        return None;
    }
    let level = host.level(host.dimension())?;
    if !is_generator(host, level, click.pos) {
        return None;
    }
    let mut generator = generator_at(host, level, click.pos);
    if generator.insert_fuel(1) == 0 {
        tell(
            host,
            click.player,
            "Integrated Dynamics: this Coal Generator's fuel slot is full".to_owned(),
        );
        return Some(InteractionResult::Fail);
    }
    if !set_generator(host, level, click.pos, generator) {
        return None;
    }
    let resource = ItemResource::of(stack);
    let place = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let _ = host.transaction(|host, tx| Ok::<u32, ()>(place.extract(host, tx, &resource, 1)));
    tell(
        host,
        click.player,
        format!(
            "Integrated Dynamics: coal in the Coal Generator (fuel {})",
            generator.fuel()
        ),
    );
    Some(InteractionResult::Success)
}

/// Clicking a Variable Store with a Variable Card puts an `integer:0` typed
/// value into an empty store (upstream's card carries its value from the logic
/// programmer; that machine and its screen are gaps, so the value itself is
/// set with `/integrateddynamics variable`, operator-only like `aspect`). A
/// store that already holds a value keeps it, and the card is not consumed.
pub(crate) fn on_store_use_item_on(
    host: &mut dyn ServerHost,
    event: &mut UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    let click = event.click;
    let stack = click.stack?;
    if stack.item().id(host) != CARD {
        return None;
    }
    if click.dimension.key().id() != host.dimension() {
        return None;
    }
    let level = host.level(host.dimension())?;
    if !is_store(host, level, click.pos) {
        return None;
    }
    if typed_at(host, level, click.pos).is_some() {
        tell(
            host,
            click.player,
            "Integrated Dynamics: this Variable Store already holds a variable value".to_owned(),
        );
        return Some(InteractionResult::Fail);
    }
    if !set_typed_value(host, level, click.pos, TypedValue::Integer(0)) {
        return None;
    }
    let resource = ItemResource::of(stack);
    let place = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let _ = host.transaction(|host, tx| Ok::<u32, ()>(place.extract(host, tx, &resource, 1)));
    tell(
        host,
        click.player,
        "Integrated Dynamics: integer:0 in the Variable Store".to_owned(),
    );
    Some(InteractionResult::Success)
}

/// One cable tick: queue the cable for the level tick's end. The tick itself
/// writes nothing; the network is recomputed where the block entity is back in
/// the world.
pub(crate) fn on_block_entity_tick(
    host: &mut dyn ServerHost,
    event: &mut BlockEntityTickEvent<'_>,
) {
    let dimension = host.dimension();
    with_state(|state| state.queued.insert((dimension, event.pos)));
}

/// After the level's tick: recompute every queued cable network. The channel is
/// the strongest reader input on the network, stored on every cable in it.
pub(crate) fn on_level_tick_post(host: &mut dyn ServerHost, level: LevelRef) {
    let dimension = host.dimension();
    // Slice 8: burn every generator that ticked, before the cables recompute,
    // so a facing Machine Reader's channel carries this tick's generation.
    let generators: Vec<Pos> = with_state(|state| {
        let this_level: Vec<Pos> = state
            .generators
            .iter()
            .filter(|(queued_dimension, _)| *queued_dimension == dimension)
            .map(|(_, pos)| *pos)
            .collect();
        for pos in &this_level {
            state.generators.remove(&(dimension, *pos));
        }
        this_level
    });
    if !generators.is_empty() {
        let burn_ticks = coal_burn_ticks(&*host);
        for pos in generators {
            if !is_generator(&*host, level, pos) {
                continue;
            }
            let mut generator = generator_at(&*host, level, pos);
            let before = generator;
            generator.tick(burn_ticks);
            if generator != before {
                let _ = set_generator(host, level, pos, generator);
            }
        }
    }
    let queued: Vec<Pos> = with_state(|state| {
        let this_level: Vec<Pos> = state
            .queued
            .iter()
            .filter(|(queued_dimension, _)| *queued_dimension == dimension)
            .map(|(_, pos)| *pos)
            .collect();
        for pos in &this_level {
            state.queued.remove(&(dimension, *pos));
        }
        this_level
    });
    if queued.is_empty() {
        return;
    }
    let mut done: HashSet<Pos> = HashSet::new();
    let mut budget = Budget::new(MAX_CELLS_PER_TICK);
    let mut deferred: Vec<Pos> = Vec::new();
    for start in queued {
        // The reads borrow the host immutably (each its own short reborrow, so
        // the inventory capability query below may take it mutably); the writes
        // below need it mutably, so each network's plan is complete before
        // anything is written.
        let (network, readings) = {
            if done.contains(&start) || !is_cable(&*host, level, start) {
                continue;
            }
            // A capped walk returns a start-dependent subset of an oversized network, so every
            // other queued cable of that network would walk it again in the same tick. The budget
            // bounds the tick: the starts that do not fit are re-queued for the next one, and
            // every cell a walk returned is excluded from the later starts either way.
            let walk = |pos: Pos| is_cable(&*host, level, pos);
            let network = collect_network(start, walk, MAX_NETWORK);
            done.extend(network.iter().copied());
            if !budget.take(network.len()) {
                deferred.push(start);
                continue;
            }
            let mut readings = Vec::new();
            for &pos in &network {
                let Some(parts) = parts_effective_at(&*host, level, pos) else {
                    continue;
                };
                for face in parts.reader_faces() {
                    // The reader samples the block on its own face, as upstream's
                    // `getSignal(targetPos, targetSide)` does: the target's signal
                    // toward the cable.
                    let target = neighbours(pos)[face];
                    let toward_cable = Direction::ALL[face].opposite();
                    readings.push(level.signal(&*host, target, toward_cable).unwrap_or(0));
                }
                for face in parts.world_reader_faces() {
                    // A world reader samples the block on its own face too: upstream's
                    // world aspects read `getMaxLocalRawBrightness(target)`.
                    let target = neighbours(pos)[face];
                    let aspect = world_aspect(&*host, level, pos, face);
                    readings.push(i32::from(world_reading(
                        aspect,
                        world_view(&*host, level, target),
                    )));
                }
                // Slice 3: a Variable Store touching this cable feeds its typed
                // value's redstone level into the same channel, as a reader does.
                // The stored value itself stays exact in the store (see `info`).
                for target in neighbours(pos) {
                    if is_store(&*host, level, target)
                        && let Some(value) = typed_at(&*host, level, target)
                    {
                        readings.push(i32::from(value.redstone_level()));
                    }
                }
                // An inventory reader samples the container on its own face through
                // that block's side toward the cable, as upstream's inventory
                // aspects read the target's item handler on the part's side. The
                // exact count feeds only the channel here (clamped 0..15); the
                // `info` readout reports it exact. (After the immutable reads:
                // the capability query takes the mutable host.)
                for face in parts.inventory_reader_faces() {
                    let target = neighbours(pos)[face];
                    let aspect = inventory_aspect(&*host, level, pos, face);
                    let side = Direction::ALL[face].opposite();
                    let counts = inventory_counts(&mut *host, level, target, side);
                    readings.push(i32::from(inventory_redstone_level(inventory_reading(
                        aspect, &counts,
                    ))));
                }
                // A fluid reader samples the tank on its own face through that
                // block's side toward the cable, as upstream's fluid aspects
                // read the target's fluid handler on the part's side. The
                // exact amount feeds only the channel here (clamped 0..15);
                // the `info` readout reports it exact.
                for face in parts.fluid_reader_faces() {
                    let target = neighbours(pos)[face];
                    let aspect = fluid_aspect(&*host, level, pos, face);
                    let side = Direction::ALL[face].opposite();
                    let tanks = fluid_tanks(&mut *host, level, target, side);
                    readings.push(i32::from(fluid_redstone_level(fluid_reading(
                        aspect, &tanks,
                    ))));
                }
                // A machine reader samples the storage on its own face through
                // that block's side toward the cable, as upstream's machine
                // energy aspects read the target's energy storage on the part's
                // side. The exact stored FE feeds only the channel here
                // (clamped 0..15); the `info` readout reports it exact.
                for face in parts.machine_reader_faces() {
                    let target = neighbours(pos)[face];
                    let aspect = machine_aspect(&*host, level, pos, face);
                    let side = Direction::ALL[face].opposite();
                    let (stored, capacity) = energy_at(&mut *host, level, target, side);
                    readings.push(i32::from(machine_redstone_level(machine_reading(
                        aspect, stored, capacity,
                    ))));
                }
            }
            (network, readings)
        };
        let value = channel_value(&readings);
        for pos in network {
            done.insert(pos);
            let Some(parts) = parts_at(host, level, pos) else {
                continue;
            };
            let changed = set_value(host, level, pos, value);
            with_state(|state| state.values.insert((dimension, pos), value));
            // A changed answer notifies the neighbours; while the cable emits,
            // it re-notifies each tick so a consumer that missed the change
            // (a lamp toggling on its own delayed tick) reads it again.
            if (changed || (parts.has_writer() && value > 0))
                && let Some(source) = level.block_state(host, pos)
            {
                let _ = level.update_neighbors(host, pos, source, NeighbourUpdate::Neighbours);
            }
        }
    }
    if !deferred.is_empty() {
        with_state(|state| {
            for pos in deferred {
                state.queued.insert((dimension, pos));
            }
        });
    }
}

/// A block changed: a cable replaced by another block no longer answers a signal, so its cached
/// channel value (and any queued tick) is dropped instead of being kept until the level unloads.
pub(crate) fn on_block_changed(level: &dyn LevelHost, event: &mut BlockChangedEvent) {
    let was_cable = level.state_block(event.old) == Some(CABLE);
    let is_cable = level.state_block(event.new) == Some(CABLE);
    let was_generator = level.state_block(event.old) == Some(GENERATOR);
    let is_generator = level.state_block(event.new) == Some(GENERATOR);
    if (!was_cable || is_cable) && (!was_generator || is_generator) {
        return;
    }
    let dimension = event.dimension.key().id();
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    with_state(|state| {
        if was_cable && !is_cable {
            state.values.remove(&(dimension, pos));
            state.queued.remove(&(dimension, pos));
        }
        if was_generator && !is_generator {
            state.generators.remove(&(dimension, pos));
        }
    });
}

/// A chunk unloaded: cables in it are no longer in service, so their cached values go too. The
/// saved compounds keep the values a reload restores from.
pub(crate) fn on_chunk_unload(dimension: &str, chunk: [i32; 2]) {
    with_state(|state| {
        state
            .values
            .retain(|(kept, pos), _| !(*kept == dimension && in_chunk(*pos, chunk)));
        state
            .queued
            .retain(|(kept, pos)| !(*kept == dimension && in_chunk(*pos, chunk)));
        state
            .generators
            .retain(|(kept, pos)| !(*kept == dimension && in_chunk(*pos, chunk)));
    });
}

/// A level closed: drop what was kept for it (its queued ticks and its channel
/// values). The saved compounds keep the values a reload restores from.
pub(crate) fn on_level_unload(dimension: &str) {
    with_state(|state| {
        state.queued.retain(|(kept, _)| *kept != dimension);
        state.generators.retain(|(kept, _)| *kept != dimension);
        state.values.retain(|(kept, _), _| *kept != dimension);
    });
}

/// Save a cable's channel value; answers whether it changed.
fn set_value(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, value: u8) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Tag::Compound(entity.data(host).unwrap_or_default());
    if matches!(data.get(VALUE_TAG), Some(Tag::Int(current)) if *current == i32::from(value)) {
        return false;
    }
    let Tag::Compound(entries) = &mut data else {
        return false;
    };
    entries.insert(VALUE_TAG.into(), Tag::Int(i32::from(value)));
    let Tag::Compound(entries) = data else {
        return false;
    };
    entity.merge_data(host, entries).unwrap_or(false)
}

/// `block_signal`: a writer face answers the cable's channel value as a weak
/// signal; every other face answers 0. No strong (direct) output, as upstream's
/// writer aspect defaults to `direct = false`.
pub(crate) fn on_block_signal(level: &dyn LevelHost, event: &mut BlockSignalEvent) {
    let Some(parts) = parts_in_level(level, event.state) else {
        return;
    };
    let dimension = event.dimension.key().id();
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    let value = with_state(|state| state.values.get(&(dimension, pos)).copied()).unwrap_or(0);
    // The hook's `face` is the side that touches the block reading it (the
    // emitting face), as `block_signal` documents.
    let Some(face) = face_of_normal(event.face.normal()) else {
        return;
    };
    event.signal = signal_for_face(parts, value, face, event.direct);
}

/// `is_signal_source`: a cable with a writer is one, so redstone wire beside it
/// connects.
pub(crate) fn on_is_signal_source(level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
    if parts_in_level(level, event.state).is_some_and(is_signal_source) {
        event.source = true;
    }
}

/// Clicking a cable face with a reader or writer places that part on the face
/// (upstream's `ItemPart.useOn`); the item is consumed outside creative. A face
/// that already holds a part is left for the (unported) screen.
pub(crate) fn on_use_item_on(
    host: &mut dyn ServerHost,
    event: &mut UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    let click = event.click;
    let stack = click.stack?;
    let held = stack.item().id(host);
    let part = match held.as_str() {
        crate::READER => Part::Reader,
        crate::WRITER => Part::Writer,
        crate::WORLD_READER => Part::WorldReader,
        crate::INVENTORY_READER => Part::InventoryReader,
        crate::FLUID_READER => Part::FluidReader,
        crate::MACHINE_READER => Part::MachineReader,
        _ => return None,
    };
    let face = face_of_normal(click.hit.face)?;
    if click.dimension.key().id() != host.dimension() {
        return None;
    }
    let level = host.level(host.dimension())?;
    if part == Part::MachineReader {
        // Slice 7 saves the Machine Reader in the cable's block entity, not
        // a blockstate value (the state census in `notes.md`): the click
        // writes the face's `machine_<face>` flag instead of a property.
        let effective = parts_effective_at(host, level, click.pos)?;
        if effective.get(face) != Some(Part::None) {
            tell(
                host,
                click.player,
                format!(
                    "Integrated Dynamics: this cable face already holds a part ({})",
                    FACE_NAMES[face]
                ),
            );
            return Some(InteractionResult::Fail);
        }
        if !set_machine_flag(host, level, click.pos, face, true) {
            return None;
        }
        set_aspect(host, level, click.pos, face, "none");
        let resource = ItemResource::of(stack);
        let place = ItemPlace::PlayerHand {
            player: click.player,
            hand: click.hand,
        };
        let _ = host.transaction(|host, tx| Ok::<u32, ()>(place.extract(host, tx, &resource, 1)));
        tell(
            host,
            click.player,
            format!(
                "Integrated Dynamics: {} on the {} side",
                part.name(),
                FACE_NAMES[face]
            ),
        );
        return Some(InteractionResult::Success);
    }
    let property = face_property(face);
    if level.block_property(host, click.pos, &property).as_deref() != Some("none") {
        // A face that holds a part is refused; the placed-part screen is out of
        // this slice, so the click ends without a second part.
        tell(
            host,
            click.player,
            format!(
                "Integrated Dynamics: this cable face already holds a part ({})",
                FACE_NAMES[face]
            ),
        );
        return Some(InteractionResult::Fail);
    }
    if !host.set_block_property(click.pos, &property, part.name()) {
        return None;
    }
    // A fresh part starts with no aspect; a World Reader then reads its default
    // (the light level) until an operator selects another.
    set_aspect(host, level, click.pos, face, "none");
    // A creative hand gives the item without losing it: the engine's own place
    // rules decide, so this is one extract, not a game-mode branch.
    let resource = ItemResource::of(stack);
    let place = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let _ = host.transaction(|host, tx| Ok::<u32, ()>(place.extract(host, tx, &resource, 1)));
    tell(
        host,
        click.player,
        format!(
            "Integrated Dynamics: {} on the {} side",
            part.name(),
            FACE_NAMES[face]
        ),
    );
    Some(InteractionResult::Success)
}

/// Declare `/integrateddynamics info|part|probe|aspect`.
pub(crate) fn on_register_commands(
    _host: &mut dyn ServerHost,
    event: &mut RegisterCommandsEvent<'_>,
) {
    event
        .commands
        .push(Command::new("integrateddynamics info <pos:block_pos>"));
    event.commands.push(Command::new(
        "integrateddynamics part <pos:block_pos> <face:word> <part:word>",
    ));
    event.commands.push(Command::new(
        "integrateddynamics aspect <pos:block_pos> <face:word> <aspect:word>",
    ));
    event
        .commands
        .push(Command::new("integrateddynamics probe <pos:block_pos>"));
    event.commands.push(Command::new(
        "integrateddynamics variable <pos:block_pos> <type:word> <value:word>",
    ));
    event.commands.push(Command::new(
        "integrateddynamics battery <pos:block_pos> <amount:word>",
    ));
    event.commands.push(Command::new(
        "integrateddynamics fuel <pos:block_pos> <count:word>",
    ));
}

/// Run `/integrateddynamics info <x> <y> <z>` (the harness readout: parts,
/// aspects, channel value and status), `/integrateddynamics part <x> <y> <z>
/// <face> <none|reader|writer|world_reader|inventory_reader>` or `/integrateddynamics aspect <x>
/// <y> <z> <face> <aspect>` (the harness paths for a part and for the World
/// Reader's aspect, since `ctl interact` reaches only a visible face and the
/// part screen is a gap), or `/integrateddynamics probe <x> <y> <z>` (the
/// strongest signal reaching a position).
pub(crate) fn on_run_mod_command(
    host: &mut dyn ServerHost,
    event: &mut RunModCommandEvent<'_>,
) -> Flow {
    let invocation = event.command;
    let mut literals = invocation.literals.iter().map(String::as_str);
    if literals.next() != Some("integrateddynamics") {
        return Flow::Continue;
    }
    let Some(subcommand) = literals.next() else {
        return Flow::Continue;
    };
    let Some(dimension) = invocation.dimension.id(host) else {
        reply(host, "Integrated Dynamics: that dimension is not known.");
        return Flow::Cancel;
    };
    let Some(level) = host.level(&dimension) else {
        reply(host, "Integrated Dynamics: that dimension is not loaded.");
        return Flow::Cancel;
    };
    let Some(pos) = block_pos(invocation, "pos") else {
        reply(host, "Usage: /integrateddynamics <subcommand> <x> <y> <z>");
        return Flow::Cancel;
    };
    match subcommand {
        "info" => {
            if is_store(host, level, pos) {
                let [x, y, z] = pos;
                match typed_at(host, level, pos) {
                    Some(value) => reply(
                        host,
                        &format!(
                            "Variable Store at {x},{y},{z}: variable {}",
                            value.exact_string()
                        ),
                    ),
                    None => reply(
                        host,
                        &format!("Variable Store at {x},{y},{z}: variable none"),
                    ),
                }
                return Flow::Cancel;
            }
            if is_battery(host, level, pos) {
                let [x, y, z] = pos;
                let energy = battery_energy_at(&*host, level, pos);
                reply(
                    host,
                    &format!("Energy Battery at {x},{y},{z}: energy {energy}"),
                );
                return Flow::Cancel;
            }
            if is_generator(host, level, pos) {
                let generator = generator_at(host, level, pos);
                reply(host, &generator_line(pos, generator));
                return Flow::Cancel;
            }
            let Some(parts) = parts_effective_at(host, level, pos) else {
                reply(host, "Integrated Dynamics: no Logic Cable there.");
                return Flow::Cancel;
            };
            let [x, y, z] = pos;
            reply(
                host,
                &format!("Logic Cable at {x},{y},{z}: parts {}", parts_line(parts)),
            );
            let value = cable_value(host, level, pos);
            reply(
                host,
                &format!(
                    "Logic Cable at {x},{y},{z}: value {value}; status {}",
                    status_for(parts, value).name()
                ),
            );
            let aspects = aspects_line(host, level, pos, parts);
            if !aspects.is_empty() {
                reply(
                    host,
                    &format!("Logic Cable at {x},{y},{z}: aspects {aspects}"),
                );
            }
            let inventories = inventories_line(&mut *host, level, pos, parts);
            if !inventories.is_empty() {
                reply(
                    host,
                    &format!("Logic Cable at {x},{y},{z}: inventories {inventories}"),
                );
            }
            let fluids = fluids_line(&mut *host, level, pos, parts);
            if !fluids.is_empty() {
                reply(
                    host,
                    &format!("Logic Cable at {x},{y},{z}: fluids {fluids}"),
                );
            }
            let energies = energies_line(&mut *host, level, pos, parts);
            if !energies.is_empty() {
                reply(
                    host,
                    &format!("Logic Cable at {x},{y},{z}: energies {energies}"),
                );
            }
        }
        "part" => {
            let Some(face) = word(invocation, "face")
                .and_then(|name| FACE_NAMES.iter().position(|k| *k == name))
            else {
                reply(
                    host,
                    "Integrated Dynamics: unknown face (down|up|north|south|west|east)",
                );
                return Flow::Cancel;
            };
            let Some(part) = word(invocation, "part").and_then(Part::from_name) else {
                reply(
                    host,
                    "Integrated Dynamics: unknown part (none|reader|writer|world_reader|inventory_reader|fluid_reader|machine_reader)",
                );
                return Flow::Cancel;
            };
            // This command edits a cable at any loaded coordinates with no part cost: it is a
            // harness path for a click the test client cannot aim, so it requires the operator
            // level. An ordinary player places parts with the item (`use_item_on`), which pays
            // the item and needs reach.
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics part needs operator permission; \
                     place a part by right-clicking the cable with it.",
                );
                return Flow::Cancel;
            }
            // The write helpers act in the level in place, so a part is only set
            // in the level this command runs in (not through `execute in`).
            if dimension != host.dimension() {
                reply(
                    host,
                    "Integrated Dynamics: run this command in the cable's dimension.",
                );
                return Flow::Cancel;
            }
            let is_cable = level
                .block_state(host, pos)
                .and_then(|state| parts_of_state(host, state))
                .is_some();
            if !is_cable {
                reply(host, "Integrated Dynamics: no Logic Cable there.");
                return Flow::Cancel;
            }
            if part == Part::MachineReader {
                // Slice 7 saves the Machine Reader in the cable's block
                // entity, not a blockstate value (see `machine_tag`): clear
                // the face's state part, then set its saved flag.
                let _ = host.set_block_property(pos, &face_property(face), Part::None.name());
                if set_machine_flag(host, level, pos, face, true) {
                    set_aspect(host, level, pos, face, "none");
                    let [x, y, z] = pos;
                    reply(
                        host,
                        &format!(
                            "Logic Cable at {x},{y},{z}: {} on the {} side",
                            part.name(),
                            FACE_NAMES[face]
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the part could not be set.");
                }
                return Flow::Cancel;
            }
            if host.set_block_property(pos, &face_property(face), part.name()) {
                // Any other part (or none) on the face replaces a saved
                // Machine Reader there.
                let _ = set_machine_flag(host, level, pos, face, false);
                // A face that changes part starts without an aspect, so a world reader placed
                // later reads its default rather than a stale selection.
                set_aspect(host, level, pos, face, "none");
                let [x, y, z] = pos;
                reply(
                    host,
                    &format!(
                        "Logic Cable at {x},{y},{z}: {} on the {} side",
                        part.name(),
                        FACE_NAMES[face]
                    ),
                );
            } else {
                reply(host, "Integrated Dynamics: the part could not be set.");
            }
        }
        "aspect" => {
            let Some(face) = word(invocation, "face")
                .and_then(|name| FACE_NAMES.iter().position(|k| *k == name))
            else {
                reply(
                    host,
                    "Integrated Dynamics: unknown face (down|up|north|south|west|east)",
                );
                return Flow::Cancel;
            };
            // A Fluid Reader's aspect names are its own (`amount`); selecting
            // one goes through the same operator-only harness path as the World
            // Reader's, and an unknown name is refused by name.
            let face_parts = parts_effective_at(host, level, pos);
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::FluidReader)) {
                let Some(aspect) = word(invocation, "aspect").and_then(FluidAspect::from_name)
                else {
                    let names: Vec<&str> = FluidAspect::ALL
                        .iter()
                        .map(|aspect| aspect.name())
                        .collect();
                    reply(
                        host,
                        &format!("Integrated Dynamics: unknown aspect ({})", names.join("|")),
                    );
                    return Flow::Cancel;
                };
                if event.source.permission().level() < 2 {
                    reply(
                        host,
                        "Integrated Dynamics: /integrateddynamics aspect needs operator permission.",
                    );
                    return Flow::Cancel;
                }
                if dimension != host.dimension() {
                    reply(
                        host,
                        "Integrated Dynamics: run this command in the cable's dimension.",
                    );
                    return Flow::Cancel;
                }
                let [x, y, z] = pos;
                if set_aspect(host, level, pos, face, aspect.name()) {
                    reply(
                        host,
                        &format!(
                            "Fluid Reader at {x},{y},{z} ({}): aspect {}",
                            FACE_NAMES[face],
                            aspect.name()
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the aspect could not be set.");
                }
                return Flow::Cancel;
            }
            // An Inventory Reader's aspect names are its own (`count`); selecting
            // one goes through the same operator-only harness path as the World
            // Reader's, and an unknown name is refused by name.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::InventoryReader)) {
                let Some(aspect) = word(invocation, "aspect").and_then(InventoryAspect::from_name)
                else {
                    let names: Vec<&str> = InventoryAspect::ALL
                        .iter()
                        .map(|aspect| aspect.name())
                        .collect();
                    reply(
                        host,
                        &format!("Integrated Dynamics: unknown aspect ({})", names.join("|")),
                    );
                    return Flow::Cancel;
                };
                if event.source.permission().level() < 2 {
                    reply(
                        host,
                        "Integrated Dynamics: /integrateddynamics aspect needs operator permission.",
                    );
                    return Flow::Cancel;
                }
                if dimension != host.dimension() {
                    reply(
                        host,
                        "Integrated Dynamics: run this command in the cable's dimension.",
                    );
                    return Flow::Cancel;
                }
                let [x, y, z] = pos;
                if set_aspect(host, level, pos, face, aspect.name()) {
                    reply(
                        host,
                        &format!(
                            "Inventory Reader at {x},{y},{z} ({}): aspect {}",
                            FACE_NAMES[face],
                            aspect.name()
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the aspect could not be set.");
                }
                return Flow::Cancel;
            }
            // A Machine Reader's aspect names are its own (`amount`); selecting
            // one goes through the same operator-only harness path as the other
            // readers', and an unknown name is refused by name.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::MachineReader)) {
                let Some(aspect) = word(invocation, "aspect").and_then(MachineAspect::from_name)
                else {
                    let names: Vec<&str> = MachineAspect::ALL
                        .iter()
                        .map(|aspect| aspect.name())
                        .collect();
                    reply(
                        host,
                        &format!("Integrated Dynamics: unknown aspect ({})", names.join("|")),
                    );
                    return Flow::Cancel;
                };
                if event.source.permission().level() < 2 {
                    reply(
                        host,
                        "Integrated Dynamics: /integrateddynamics aspect needs operator permission.",
                    );
                    return Flow::Cancel;
                }
                if dimension != host.dimension() {
                    reply(
                        host,
                        "Integrated Dynamics: run this command in the cable's dimension.",
                    );
                    return Flow::Cancel;
                }
                let [x, y, z] = pos;
                if set_aspect(host, level, pos, face, aspect.name()) {
                    reply(
                        host,
                        &format!(
                            "Machine Reader at {x},{y},{z} ({}): aspect {}",
                            FACE_NAMES[face],
                            aspect.name()
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the aspect could not be set.");
                }
                return Flow::Cancel;
            }
            let names: Vec<&str> = WorldAspect::ALL
                .iter()
                .map(|aspect| aspect.name())
                .collect();
            let Some(aspect) = word(invocation, "aspect").and_then(WorldAspect::from_name) else {
                reply(
                    host,
                    &format!("Integrated Dynamics: unknown aspect ({})", names.join("|")),
                );
                return Flow::Cancel;
            };
            // The same harness contract as `/integrateddynamics part`: it configures a
            // part without its screen, so it needs the operator level.
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics aspect needs operator permission.",
                );
                return Flow::Cancel;
            }
            if dimension != host.dimension() {
                reply(
                    host,
                    "Integrated Dynamics: run this command in the cable's dimension.",
                );
                return Flow::Cancel;
            }
            let Some(parts) = parts_at(host, level, pos) else {
                reply(host, "Integrated Dynamics: no Logic Cable there.");
                return Flow::Cancel;
            };
            if parts.get(face) != Some(Part::WorldReader) {
                reply(
                    host,
                    &format!(
                        "Integrated Dynamics: no World Reader on the {} side",
                        FACE_NAMES[face]
                    ),
                );
                return Flow::Cancel;
            }
            let [x, y, z] = pos;
            if set_aspect(host, level, pos, face, aspect.name()) {
                reply(
                    host,
                    &format!(
                        "World Reader at {x},{y},{z} ({}): aspect {}",
                        FACE_NAMES[face],
                        aspect.name()
                    ),
                );
            } else {
                reply(host, "Integrated Dynamics: the aspect could not be set.");
            }
        }
        "variable" => {
            // The harness path for the logic programmer's value entry (a gap): it
            // writes a store at any loaded coordinates with no card cost, so it
            // requires the operator level like `part`/`aspect`. Only the integer,
            // boolean and long types this slice carries parse; every other type is
            // refused by name instead of being stored lossily.
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics variable needs operator permission.",
                );
                return Flow::Cancel;
            }
            if dimension != host.dimension() {
                reply(
                    host,
                    "Integrated Dynamics: run this command in the Variable Store's dimension.",
                );
                return Flow::Cancel;
            }
            if !is_store(host, level, pos) {
                reply(host, "Integrated Dynamics: no Variable Store there.");
                return Flow::Cancel;
            }
            let Some(type_name) = word(invocation, "type") else {
                reply(
                    host,
                    "Integrated Dynamics: unknown variable type (integer|boolean|long)",
                );
                return Flow::Cancel;
            };
            if type_name != "integer" && type_name != "boolean" && type_name != "long" {
                reply(
                    host,
                    &format!(
                        "Integrated Dynamics: unknown variable type {type_name} (integer|boolean|long)"
                    ),
                );
                return Flow::Cancel;
            }
            let Some(raw) = word(invocation, "value") else {
                reply(
                    host,
                    "Integrated Dynamics: invalid variable value (integer|boolean|long)",
                );
                return Flow::Cancel;
            };
            let Some(value) = TypedValue::parse(type_name, raw) else {
                reply(
                    host,
                    &format!("Integrated Dynamics: invalid {type_name} variable value: {raw}"),
                );
                return Flow::Cancel;
            };
            let [x, y, z] = pos;
            if set_typed_value(host, level, pos, value) {
                reply(
                    host,
                    &format!(
                        "Variable Store at {x},{y},{z}: variable {}",
                        value.exact_string()
                    ),
                );
            } else {
                reply(host, "Integrated Dynamics: the variable could not be set.");
            }
        }
        "battery" => {
            // The harness charge path for the Energy Battery (upstream fills
            // it from its network and other energy handlers; neither exists
            // in this slice): it inserts FE through the pin's ENERGY
            // capability, so the declared capacity and per-call limit clamp
            // exactly as a neighbour's insert would, and the stored amount
            // reads back parsed. Operator-only like `variable`.
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics battery needs operator permission.",
                );
                return Flow::Cancel;
            }
            if dimension != host.dimension() {
                reply(
                    host,
                    "Integrated Dynamics: run this command in the Energy Battery's dimension.",
                );
                return Flow::Cancel;
            }
            if !is_battery(host, level, pos) {
                reply(host, "Integrated Dynamics: no Energy Battery there.");
                return Flow::Cancel;
            }
            let Some(raw) = word(invocation, "amount") else {
                reply(host, "Integrated Dynamics: invalid energy battery charge");
                return Flow::Cancel;
            };
            let Some(amount) = raw.parse::<u32>().ok() else {
                reply(
                    host,
                    &format!("Integrated Dynamics: invalid energy battery charge: {raw}"),
                );
                return Flow::Cancel;
            };
            let Some(handler) = level.capability(&mut *host, &ENERGY, pos, None) else {
                reply(
                    host,
                    "Integrated Dynamics: the battery could not be charged.",
                );
                return Flow::Cancel;
            };
            let _ = host.transaction(|host, tx| Ok::<u32, ()>(handler.insert(host, tx, amount)));
            let [x, y, z] = pos;
            let energy = battery_energy_at(&*host, level, pos);
            reply(
                host,
                &format!("Energy Battery at {x},{y},{z}: energy {energy}"),
            );
        }
        "fuel" => {
            // The harness fuel path for the Coal Generator (upstream fills its
            // slot from its GUI or a hopper; neither exists in this slice): it
            // puts coal in the slot clamped to the upstream stack cap, so the
            // stored count reads back parsed. Operator-only like `battery`.
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics fuel needs operator permission.",
                );
                return Flow::Cancel;
            }
            if dimension != host.dimension() {
                reply(
                    host,
                    "Integrated Dynamics: run this command in the Coal Generator's dimension.",
                );
                return Flow::Cancel;
            }
            if !is_generator(host, level, pos) {
                reply(host, "Integrated Dynamics: no Coal Generator there.");
                return Flow::Cancel;
            }
            let Some(raw) = word(invocation, "count") else {
                reply(host, "Integrated Dynamics: invalid coal generator fuel");
                return Flow::Cancel;
            };
            let Some(count) = raw.parse::<i32>().ok() else {
                reply(
                    host,
                    &format!("Integrated Dynamics: invalid coal generator fuel: {raw}"),
                );
                return Flow::Cancel;
            };
            let mut generator = generator_at(host, level, pos);
            generator.insert_fuel(count);
            if set_generator(host, level, pos, generator) {
                reply(host, &generator_line(pos, generator));
            } else {
                reply(
                    host,
                    "Integrated Dynamics: the generator could not be fuelled.",
                );
            }
        }
        "probe" => {
            let signal = level.best_neighbor_signal(host, pos).unwrap_or(0);
            let [x, y, z] = pos;
            reply(
                host,
                &format!("Probe at {x},{y},{z}: neighbour signal {signal}"),
            );
        }
        _ => reply(
            host,
            "Usage: /integrateddynamics info <x> <y> <z> | part <x> <y> <z> <face> <part> | aspect <x> <y> <z> <face> <aspect> | variable <x> <y> <z> <type> <value> | battery <x> <y> <z> <amount> | fuel <x> <y> <z> <count> | probe <x> <y> <z>",
        ),
    }
    Flow::Cancel
}

/// The channel value saved in a cable block entity, 0 when there is none.
fn cable_value(host: &dyn Host, level: LevelRef, pos: Pos) -> u8 {
    let Some(entity) = host.block_entity(level, pos) else {
        return 0;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(VALUE_TAG) {
        Some(Tag::Int(value)) => (*value).clamp(0, 15) as u8,
        _ => 0,
    }
}

/// The parts of a cable as `down=none,north=reader`.
fn parts_line(parts: PartSlots) -> String {
    (0..FACE_COUNT)
        .map(|face| {
            format!(
                "{}={}",
                FACE_NAMES[face],
                parts.get(face).unwrap_or(Part::None).name()
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The readers' aspects on a cable as `north=light,west=count`; empty when
/// the cable has no reader with an aspect (the readout then says nothing).
fn aspects_line(host: &dyn Host, level: LevelRef, pos: Pos, parts: PartSlots) -> String {
    let world = parts.world_reader_faces().map(|face| {
        format!(
            "{}={}",
            FACE_NAMES[face],
            world_aspect(host, level, pos, face).name()
        )
    });
    let inventory = parts.inventory_reader_faces().map(|face| {
        format!(
            "{}={}",
            FACE_NAMES[face],
            inventory_aspect(host, level, pos, face).name()
        )
    });
    let fluid = parts.fluid_reader_faces().map(|face| {
        format!(
            "{}={}",
            FACE_NAMES[face],
            fluid_aspect(host, level, pos, face).name()
        )
    });
    let machine = parts.machine_reader_faces().map(|face| {
        format!(
            "{}={}",
            FACE_NAMES[face],
            machine_aspect(host, level, pos, face).name()
        )
    });
    world
        .chain(inventory)
        .chain(fluid)
        .chain(machine)
        .collect::<Vec<_>>()
        .join(",")
}

/// The Inventory Readers' exact readings on a cable as `west=count:25` (the
/// aspect name and its exact, unclamped value — the channel value above is
/// the same reading clamped to 0..15); empty when the cable has none.
fn inventories_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    parts: PartSlots,
) -> String {
    parts
        .inventory_reader_faces()
        .map(|face| {
            let target = neighbours(pos)[face];
            let side = Direction::ALL[face].opposite();
            let aspect = inventory_aspect(&*host, level, pos, face);
            let counts = inventory_counts(&mut *host, level, target, side);
            // `fillratio` is upstream's double: its exact quotient is the
            // readout (see slice 11's machine fillratio), while
            // `inventory_reading` carries only the channel clamp.
            let value = match aspect {
                InventoryAspect::FillRatio => format!("{}", inventory_fill_ratio(&counts)),
                _ => format!("{}", inventory_reading(aspect, &counts)),
            };
            format!("{}={}:{}", FACE_NAMES[face], aspect.name(), value)
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The Fluid Readers' exact readings on a cable as `east=amount:1000` (the
/// aspect name and its exact, unclamped millibuckets — the channel value above
/// is the same reading clamped to 0..15); empty when the cable has none.
fn fluids_line(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, parts: PartSlots) -> String {
    parts
        .fluid_reader_faces()
        .map(|face| {
            let target = neighbours(pos)[face];
            let side = Direction::ALL[face].opposite();
            let aspect = fluid_aspect(&*host, level, pos, face);
            let tanks = fluid_tanks(&mut *host, level, target, side);
            // `fillratio` is upstream's double: its exact quotient is the
            // readout (see slice 11's machine fillratio), while
            // `fluid_reading` carries only the channel clamp.
            let value = match aspect {
                FluidAspect::FillRatio => {
                    let (amount, capacity) = tanks.first().copied().unwrap_or((0, 0));
                    format!("{}", fluid_fill_ratio(amount, capacity))
                }
                _ => format!("{}", fluid_reading(aspect, &tanks)),
            };
            format!("{}={}:{}", FACE_NAMES[face], aspect.name(), value)
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The Machine Readers' exact readings on a cable as `east=amount:500000`
/// or `east=capacity:1000000` (the aspect name and its exact, unclamped
/// stored FE or declared capacity — the channel value above is the same
/// reading clamped to 0..15); empty when the cable has none.
fn energies_line(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, parts: PartSlots) -> String {
    parts
        .machine_reader_faces()
        .map(|face| {
            let target = neighbours(pos)[face];
            let side = Direction::ALL[face].opposite();
            let aspect = machine_aspect(&*host, level, pos, face);
            let (stored, capacity) = energy_at(&mut *host, level, target, side);
            // `fillratio` is upstream's double: its exact quotient is the
            // readout (Rust f64 Display, like upstream's Double.toString
            // shortest round-trip), while `machine_reading` carries only the
            // channel clamp the network sees.
            let value = match aspect {
                MachineAspect::FillRatio => format!("{}", machine_fill_ratio(stored, capacity)),
                _ => format!("{}", machine_reading(aspect, stored, capacity)),
            };
            format!("{}={}:{}", FACE_NAMES[face], aspect.name(), value)
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// A `block_pos` argument by name.
fn block_pos(invocation: &CommandInvocation, name: &str) -> Option<Pos> {
    match invocation.argument(name) {
        Some(CommandArgumentValue::BlockPos(pos)) => Some(*pos),
        _ => None,
    }
}

/// A `word` argument by name.
fn word<'a>(invocation: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match invocation.argument(name) {
        Some(CommandArgumentValue::String(value)) => Some(value.as_str()),
        _ => None,
    }
}

/// Answer a command's source, as the console or chat would.
fn reply(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

/// A player's on-screen feedback for a click they made.
fn tell(host: &mut dyn ServerHost, player: u128, line: String) {
    if let Some(player) = host.player(player) {
        let _ = player.tell(host, Text::literal(line));
    }
}

/// A registration the game refused is a mod bug, not a runtime condition.
pub(crate) fn warn_refused(error: impl std::fmt::Display) {
    eprintln!(
        "Integrated Dynamics: the cable block entity part was refused: {error} -- the cable will not carry a channel"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cable_state_string_gives_its_six_parts() {
        let text = "integrateddynamics:cable[part_down=none,part_east=writer,part_north=none,part_south=none,part_up=none,part_west=reader,status=active]";
        let parts = parts_from_state_string(text).expect("a cable state parses");
        assert_eq!(parts.get(0), Some(Part::None));
        assert_eq!(parts.get(1), Some(Part::None));
        assert_eq!(parts.get(2), Some(Part::None));
        assert_eq!(parts.get(3), Some(Part::None));
        assert_eq!(parts.get(4), Some(Part::Reader));
        assert_eq!(parts.get(5), Some(Part::Writer));
    }

    #[test]
    fn another_blocks_state_string_is_not_a_cable() {
        assert_eq!(
            parts_from_state_string(
                "minecraft:oak_stairs[facing=east,half=bottom,shape=straight,waterlogged=false]"
            ),
            None
        );
    }

    #[test]
    fn a_cable_state_missing_a_face_is_refused() {
        let text = "integrateddynamics:cable[part_down=none,part_east=writer,part_north=none,part_south=none,part_up=none]";
        assert_eq!(parts_from_state_string(text), None);
    }

    #[test]
    fn an_unknown_part_value_is_refused() {
        let text = "integrateddynamics:cable[part_down=none,part_east=reader,part_north=none,part_south=none,part_up=sensor,part_west=none,status=active]";
        assert_eq!(parts_from_state_string(text), None);
    }

    #[test]
    fn a_state_without_properties_is_not_a_cable() {
        assert_eq!(parts_from_state_string("integrateddynamics:cable"), None);
    }

    #[test]
    fn the_face_property_names_the_engine_faces() {
        assert_eq!(face_property(0), "part_down");
        assert_eq!(face_property(1), "part_up");
        assert_eq!(face_property(2), "part_north");
        assert_eq!(face_property(3), "part_south");
        assert_eq!(face_property(4), "part_west");
        assert_eq!(face_property(5), "part_east");
    }

    #[test]
    fn one_level_tick_spends_a_bounded_cell_budget() {
        let mut budget = Budget::new(4096);
        for _ in 0..4 {
            assert!(budget.take(MAX_NETWORK), "a full network fits the budget");
        }
        assert!(
            !budget.take(MAX_NETWORK),
            "the fifth network is deferred, not walked"
        );
        assert_eq!(budget.left(), 0);
        assert!(!budget.take(1), "an empty budget buys nothing");
        assert_eq!(Budget::new(0).left(), 0);
        // A budget is all-or-nothing: a network is never partially processed.
        let mut small = Budget::new(10);
        assert!(!small.take(11));
        assert_eq!(small.left(), 10, "a refused take changes nothing");
        assert!(small.take(10));
    }

    #[test]
    fn a_stored_cable_belongs_to_the_chunk_it_is_in() {
        // Chunk 0 holds 0..=15 and chunk -1 holds -16..=-1: floor division, not `>>`.
        assert!(in_chunk([0, 70, 15], [0, 0]));
        assert!(in_chunk([15, 70, 0], [0, 0]));
        assert!(in_chunk([15, 70, -1], [0, -1]));
        assert!(in_chunk([-16, 70, -16], [-1, -1]));
        assert!(!in_chunk([-1, 70, 0], [0, 0]));
        assert!(!in_chunk([16, 70, 0], [0, 0]));
    }
}
