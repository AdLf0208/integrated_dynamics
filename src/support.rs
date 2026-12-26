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
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Mutex, OnceLock};

use mod_api::{
    BlockChangedEvent, BlockDropsEvent, BlockEntityEvent, BlockEntityTickEvent, BlockKey,
    BlockSignalEvent, BlockState, BlockUpdateFlags, Command, CommandArgumentValue,
    CommandInvocation, Compound, Direction, ENERGY, FLUIDS, Flow, Host, HostTransaction, ITEMS,
    Identifier, InteractionResult, IsSignalSourceEvent, ItemKey, ItemPlace, ItemResource,
    LevelHost, LevelRef, LevelSide, LevelWriteHost, LightLayer, ModEnergyBuffer, ModFluidTanks,
    NeighbourUpdate, NoteBlockPlayEvent, OnBlockPlacedByEvent, RandomTickEvent,
    RegisterCommandsEvent, Registrar, RunModCommandEvent, ServerHost, SoundSource, Tag, Text,
    UseItemOnEvent,
};

use crate::runtime::{
    AUDIO_INSTRUMENTS, AudioAspect, BATTERY_CAPACITY, BlockAspect, BlockTextView, BlockView,
    COAL_BURN_TICKS, CRYSTALIZED_MENRIL_BLOCK_ID, ChunkItem, CoalGenerator,
    DRYING_BASIN_TANK_CAPACITY_MB, DryingBasin, EntityAspect, FACE_COUNT, FACE_NAMES, FluidAspect,
    GENERATOR_CAPACITY, GENERATOR_FE_PER_TICK, InventoryAspect, LIQUID_CHORUS_ID,
    MECH_ENERGY_CAPACITY, MECH_MAX_DRY_TICKS, MECH_SQUEEZER_TANK_CAPACITY_MB, MENRIL_LOG_ID,
    MENRIL_RESIN_ID, MachineAspect, MechanicalDryingBasin, MechanicalDryingBasinSaved,
    MechanicalSqueezer, MechanicalSqueezerSaved, NetworkAspect, NotePlay, POPPED_CHORUS_FRUIT_ID,
    PROTO_CHORUS_ID, Part, PartSlots, Pos, ProcessFluid, SQUEEZER_TANK_CAPACITY_MB,
    SaplingRandomTick, SqueezeInput, SqueezerTank, TypedValue, WorldAspect, WorldLongView,
    WorldView, apply_operator, audio_note_sound, audio_pitch, audio_reading, audio_redstone_level,
    audio_written_play, battery_carried_energy, battery_energy_per_tick, battery_export_amount,
    battery_restored_energy, block_reading, block_redstone_level, block_text_reading,
    channel_value, collect_network, energy_role_reading, entity_reading, entity_redstone_level,
    face_of_normal, fluid_fill_ratio, fluid_reading, fluid_redstone_level, inventory_fill_ratio,
    inventory_reading, inventory_redstone_level, is_signal_source, machine_fill_ratio,
    machine_reading, machine_redstone_level, mech_drying_recipe, menril_can_grow, menril_soil_ok,
    menril_tree_at, neighbours, network_reading, network_redstone_level, sapling_random_tick,
    signal_for_face, squeeze_recipe, status_for, world_integer_reading, world_long_reading,
    world_reading,
};
use crate::{
    BASIN, BATTERY, CABLE, CARD, GENERATOR, LEAVES, MECHBASIN, MECHSQUEEZER, MENRIL_LOG, SAPLING,
    SQUEEZER, STORE,
};

// The Effect Writer's two names, imported apart from the big list above so that
// adding them cannot reflow it (rustfmt owns that block's layout).
use crate::runtime::{EffectAspect, effect_duration};
use mod_api::{ActiveEffect, LivingRef};

// The Inventory Writer's rules and item, imported apart like the effect names.
use crate::runtime::{
    InventoryDirection, inventory_extract_amount, inventory_extract_readout,
    inventory_extract_slot_amount, inventory_insert_amount, inventory_insert_slot_amount,
    inventory_slot,
};
// The Machine Writer's insert rule, imported apart like the effect names.
use crate::runtime::energy_insert_amount;
// The Entity Writer's rotation rule, imported apart like the effect names.
use crate::runtime::entity_written_rotation;
// The Audio Writer's sound-aspect rules, imported apart like the effect names.
use crate::runtime::{AudioWriterAspect, audio_sound_from_input, audio_written_sound};
// The Extra-Dimensional Reader's aspect and rules, imported apart like the effect names.
use crate::runtime::{
    ExtraDimensionalAspect, extra_dimensional_reading, extra_dimensional_redstone_level,
    extra_dimensional_tps,
};
use mod_api::ItemStack;

/// The cable block entity's saved channel value.
const VALUE_TAG: &str = "value";
/// A Variable Store's saved typed value: its type name (`integer`/`boolean`/
/// `long`/`double`/`string`/`list`) and the exact value (`var_int`/`var_long`
/// as a long tag, `var_bool` as a byte, `var_double` as a double tag (its IEEE
/// bits), `var_string` as text, `var_list` as a list of element compounds of
/// this same shape). The kind tag selects the payload; a kind switch leaves
/// the old payload tag in the merged compound, unread.
const VAR_KIND_TAG: &str = "var_kind";
const VAR_INT_TAG: &str = "var_int";
const VAR_BOOL_TAG: &str = "var_bool";
const VAR_LONG_TAG: &str = "var_long";
const VAR_DOUBLE_TAG: &str = "var_double";
const VAR_STRING_TAG: &str = "var_string";
const VAR_LIST_TAG: &str = "var_list";
/// A declared buffer's saved amount, under the pin buffer's own key: the int
/// `energy` in the block entity's saved compound is where `SimpleEnergyHandler`
/// (and the pin's `ENERGY` capability) keeps the charge, so the Energy Battery
/// and Coal Generator info readouts and the capability read the same value.
const ENERGY_TAG: &str = "energy";
/// The vanilla component a block item carries its block entity's saved data
/// in: `minecraft:block_entity_data`, applied on placement.
const BLOCK_ENTITY_DATA_TAG: &str = "minecraft:block_entity_data";
/// The Energy Battery block entity type's registry id, which its
/// `minecraft:block_entity_data` payload is tagged with (the type declared as
/// `energybattery` in this mod's namespace).
const BATTERY_TYPE_ID: &str = "integrateddynamics:energybattery";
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

/// The note-block plays the Audio Reader remembers (oldest evicted first).
/// Upstream's receiver keeps one server tick's events; the port keeps the
/// newest few so a cable recompute can still read a play back (see notes.md).
const MAX_REMEMBERED_PLAYS: usize = 256;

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
    /// Drying Basins whose block entity ticked this tick, dried at the level
    /// tick's end (before the cables recompute), by dimension name.
    basins: HashSet<(&'static str, Pos)>,
    /// Mechanical machines (squeezer or drying basin) whose block entity
    /// ticked this tick, worked at the level tick's end, by dimension name.
    mechs: HashSet<(&'static str, Pos)>,
    /// Energy Batteries whose block entity ticked this tick, auto-exported at
    /// the level tick's end (before the cables recompute), by dimension name.
    batteries: HashSet<(&'static str, Pos)>,
    /// The channel value each cable last answered, for `block_signal`: that hook
    /// is asked very often and must not read the world, so it reads this
    /// instead. The saved compound stays the truth a reload restores from.
    values: HashMap<(&'static str, Pos), u8>,
    /// Item frames by dimension and the cell they occupy, from
    /// `entity_join_level`: the pin's `entities_in` walk does not include
    /// hanging entities (its own doc says frames are not on the entity-list
    /// walk), so this registry is how a block part finds one. Each entry is an
    /// entity id, re-resolved and validated on every read; the newest few are
    /// kept per cell (a cell can hold a frame on each of two opposite faces).
    frames: HashMap<(&'static str, Pos), Vec<u32>>,
    /// Note-block plays for the Audio Reader, oldest first: the dimension, the
    /// instrument index, the note block's position and the note. Capped at
    /// [`MAX_REMEMBERED_PLAYS`]; reads scan it newest first.
    plays: VecDeque<(&'static str, NotePlay)>,
    /// The note each Audio Writer last played, by dimension, cable position and
    /// face: a writer records a play only when this changes, so a settled value
    /// does not flood the memory the reader reads.
    written: HashMap<(&'static str, Pos, usize), WrittenAudio>,
}

/// What an Audio Writer last played on a face: an instrument aspect's note
/// (`east=harp:7`) or the exact sound id a string `sound` aspect played
/// (`east=sound:minecraft:block.note_block.bell`).
#[derive(Clone, PartialEq, Eq)]
enum WrittenAudio {
    Instrument(&'static str, i32),
    Sound(String),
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
    typed_from_data(&data)
}

/// The typed value a saved compound holds: its `var_kind` selects the one
/// payload tag, and a list's elements are compounds of this same shape. An
/// element that is itself a list is refused, so the carried lists never nest.
fn typed_from_data(data: &Tag) -> Option<TypedValue> {
    match data.get(VAR_KIND_TAG)? {
        Tag::String(kind) => match kind.to_string_lossy().as_str() {
            "integer" => match data.get(VAR_INT_TAG)? {
                Tag::Long(value) => Some(TypedValue::Integer(*value)),
                Tag::Int(value) => Some(TypedValue::Integer(i64::from(*value))),
                _ => None,
            },
            "boolean" => match data.get(VAR_BOOL_TAG)? {
                Tag::Byte(value) => Some(TypedValue::Boolean(*value != 0)),
                _ => None,
            },
            "long" => match data.get(VAR_LONG_TAG)? {
                Tag::Long(value) => Some(TypedValue::Long(*value)),
                Tag::Int(value) => Some(TypedValue::Long(i64::from(*value))),
                _ => None,
            },
            "double" => match data.get(VAR_DOUBLE_TAG)? {
                // The pin's Tag::Double already holds the IEEE bits.
                Tag::Double(bits) => Some(TypedValue::Double(*bits)),
                _ => None,
            },
            "string" => match data.get(VAR_STRING_TAG)? {
                Tag::String(value) => Some(TypedValue::String(value.to_string_lossy())),
                _ => None,
            },
            "list" => match data.get(VAR_LIST_TAG)? {
                Tag::List(elements) => {
                    let mut values = Vec::with_capacity(elements.len());
                    for element in elements {
                        let value = typed_from_data(element)?;
                        if matches!(value, TypedValue::List(_)) {
                            return None;
                        }
                        values.push(value);
                    }
                    Some(TypedValue::List(values))
                }
                _ => None,
            },
            _ => None,
        },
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
    write_typed(entries, &value);
    let Tag::Compound(entries) = data else {
        return false;
    };
    entity.merge_data(host, entries).unwrap_or(false)
}

/// Save one typed value into `entries`: its `var_kind` and the one payload tag,
/// with a list's elements saved as compounds of this same shape.
fn write_typed(entries: &mut Compound, value: &TypedValue) {
    entries.insert(VAR_KIND_TAG.into(), Tag::String(value.type_name().into()));
    match value {
        TypedValue::Integer(number) => {
            entries.insert(VAR_INT_TAG.into(), Tag::Long(*number));
        }
        TypedValue::Boolean(flag) => {
            entries.insert(VAR_BOOL_TAG.into(), Tag::Byte(i8::from(*flag)));
        }
        TypedValue::Long(number) => {
            entries.insert(VAR_LONG_TAG.into(), Tag::Long(*number));
        }
        TypedValue::Double(bits) => {
            entries.insert(VAR_DOUBLE_TAG.into(), Tag::Double(*bits));
        }
        TypedValue::String(text) => {
            entries.insert(VAR_STRING_TAG.into(), Tag::String(text.as_str().into()));
        }
        TypedValue::List(elements) => {
            let items: Vec<Tag> = elements
                .iter()
                .map(|element| {
                    let mut compound = Compound::new();
                    write_typed(&mut compound, element);
                    Tag::Compound(compound)
                })
                .collect();
            entries.insert(VAR_LIST_TAG.into(), Tag::List(items));
        }
    }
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

/// The aspect of the Block Reader on `face` of the cable at `pos`: the saved
/// `aspect_<face>` name, or [`BlockAspect::PosX`] when a part was placed without
/// one (the part screen is a gap) or an unknown name was saved.
fn block_aspect(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> BlockAspect {
    let Some(entity) = host.block_entity(level, pos) else {
        return BlockAspect::PosX;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => {
            BlockAspect::from_name(&name.to_string_lossy()).unwrap_or(BlockAspect::PosX)
        }
        _ => BlockAspect::PosX,
    }
}

/// Save a reader's aspect on a cable face; false when the cable has no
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
        day_time: level.day_time(host).unwrap_or(0),
    }
}

/// What a World Reader's long aspects sample from the level: its day time
/// (`Level.getDayTime`) and game time (`Level.getGameTime`). A level that does
/// not answer reads 0 (upstream's world is never absent).
fn world_long_view(host: &dyn Host, level: LevelRef) -> WorldLongView {
    WorldLongView {
        day_time: level.day_time(host).unwrap_or(0),
        game_time: level.game_time(host).unwrap_or(0),
    }
}

/// What a Block Reader samples from the block on its face: the target's
/// position, its brightest local light (the same `getMaxLocalRawBrightness` the
/// World Reader's light aspect uses) and whether it is not air (upstream's
/// `getBlock() != Blocks.AIR`).
fn block_view(host: &dyn Host, level: LevelRef, target: Pos) -> BlockView {
    BlockView {
        pos: target,
        light: world_view(host, level, target).light,
        non_air: level
            .block(host, target)
            .is_some_and(|block| block.id(host) != "minecraft:air"),
    }
}

/// What a Block Reader's string aspects sample: the level's dimension id
/// (`world.dimension().location().toString()`) and the biome key at the target
/// (the pin's `biome_at`, the server's `LevelReader.getBiome`).
fn block_text_view(host: &dyn Host, level: LevelRef, target: Pos) -> BlockTextView {
    BlockTextView {
        dimension: level.dimension().id(host).unwrap_or_default(),
        biome: level.biome_at(host, target),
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

/// The carried item the Inventory Writer puts in its container: the mod's own
/// menril chunk, a plain item this package already carries. Upstream's writer
/// takes an itemstack from the network; the port has no variable system, so the
/// channel's count of this carried item is the slice's write (recorded in
/// `notes.md`).
const INVENTORY_WRITER_ITEM: &str = "integrateddynamics:crystalized_menril_chunk";

/// The Inventory Writer's item as a resource, resolved through the host's item
/// registry; `None` when the registry does not know it.
fn inventory_writer_resource(host: &dyn Host) -> Option<ItemResource> {
    let id = Identifier::parse(INVENTORY_WRITER_ITEM).ok()?;
    let key = host.item_key(&id)?;
    Some(ItemResource::of(&ItemStack::of(key)))
}

/// How many of `resource` the container at `target` holds, reached through
/// `side` (the target's face toward the cable): the per-slot read of the same
/// pin `ITEMS` handler the Inventory Reader counts.
fn inventory_resource_count(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: Pos,
    side: Direction,
    resource: &ItemResource,
) -> u32 {
    let Some(handler) = level.capability(&mut *host, &ITEMS, target, Some(side)) else {
        return 0;
    };
    let mut total = 0u32;
    for slot in 0..handler.size(&mut *host) {
        let held = handler.resource(&mut *host, slot);
        if held.is_some_and(|held| held.item() == resource.item()) {
            total = total.saturating_add(handler.amount(&mut *host, slot));
        }
    }
    total
}

/// Put `amount` of `resource` into the container at `target` through `side`,
/// answering how many went in: upstream's writer inserts into the target's item
/// handler on the part's side, and the pin's `ITEMS` handler is the same one.
fn insert_into_inventory(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: Pos,
    side: Direction,
    resource: &ItemResource,
    amount: u32,
) -> u32 {
    if amount == 0 {
        return 0;
    }
    let Some(handler) = level.capability(&mut *host, &ITEMS, target, Some(side)) else {
        return 0;
    };
    host.transaction(|host, tx| Ok::<u32, ()>(handler.insert_any(host, tx, resource, amount)))
        .unwrap_or(0)
}

/// Put `amount` of `resource` into one slot of the container at `target`
/// through `side`, answering how many went in: the pin's indexed `insert`
/// beside `insert_any`, in the same transaction as the whole-handler write.
fn insert_into_inventory_slot(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: Pos,
    side: Direction,
    resource: &ItemResource,
    slot: usize,
    amount: u32,
) -> u32 {
    if amount == 0 {
        return 0;
    }
    let Some(handler) = level.capability(&mut *host, &ITEMS, target, Some(side)) else {
        return 0;
    };
    host.transaction(|host, tx| Ok::<u32, ()>(handler.insert(host, tx, slot, resource, amount)))
        .unwrap_or(0)
}

/// Take `amount` of `resource` out of the container at `target` through `side`,
/// answering how many came out: the extract half of the same pin `ITEMS`
/// handler, run in a transaction like the insert. The writer has no item
/// network to hold the pulled stack, so the extracted items leave the system
/// (recorded in `notes.md`).
fn extract_from_inventory(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: Pos,
    side: Direction,
    resource: &ItemResource,
    amount: u32,
) -> u32 {
    if amount == 0 {
        return 0;
    }
    let Some(handler) = level.capability(&mut *host, &ITEMS, target, Some(side)) else {
        return 0;
    };
    host.transaction(|host, tx| Ok::<u32, ()>(handler.extract_any(host, tx, resource, amount)))
        .unwrap_or(0)
}

/// The slot an Inventory Writer on `face` addresses: the saved
/// `inventory_slot_<face>` index, or `None` for the whole handler
/// (`insert_any`/`extract_any`, the slice 44 rule).
fn inventory_writer_slot(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> Option<usize> {
    inventory_slot(saved_byte(host, level, pos, &inventory_slot_tag(face)))
}

/// How many of `resource` the container at `target` holds in one slot,
/// reached through `side` (the target's face toward the cable): the indexed
/// read of the same pin `ITEMS` handler the whole-container count reads. A
/// slot holding another item (or nothing) counts 0, because the indexed
/// extract takes none of another resource.
fn inventory_slot_count(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: Pos,
    side: Direction,
    resource: &ItemResource,
    slot: usize,
) -> u32 {
    let Some(handler) = level.capability(&mut *host, &ITEMS, target, Some(side)) else {
        return 0;
    };
    match handler.resource(&mut *host, slot) {
        Some(held) if held.item() == resource.item() => handler.amount(&mut *host, slot),
        _ => 0,
    }
}

/// Take `amount` of `resource` out of one slot of the container at `target`
/// through `side`, answering how many came out: the pin's indexed `extract`
/// beside `extract_any`, in the same transaction as the whole-handler pull.
fn extract_from_inventory_slot(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: Pos,
    side: Direction,
    resource: &ItemResource,
    slot: usize,
    amount: u32,
) -> u32 {
    if amount == 0 {
        return 0;
    }
    let Some(handler) = level.capability(&mut *host, &ITEMS, target, Some(side)) else {
        return 0;
    };
    host.transaction(|host, tx| Ok::<u32, ()>(handler.extract(host, tx, slot, resource, amount)))
        .unwrap_or(0)
}

/// The Inventory Writer's direction on `face`: the saved `aspect_<face>` name
/// (`insert` or `extract`). A part placed without one, or an unknown name,
/// reads insert rather than failing.
fn inventory_writer_direction(
    host: &dyn Host,
    level: LevelRef,
    pos: Pos,
    face: usize,
) -> InventoryDirection {
    let Some(entity) = host.block_entity(level, pos) else {
        return InventoryDirection::Insert;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => InventoryDirection::from_name(&name.to_string_lossy())
            .unwrap_or(InventoryDirection::Insert),
        _ => InventoryDirection::Insert,
    }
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

/// The aspect of the Entity Reader on `face` of the cable at `pos`: the saved
/// `aspect_<face>` name, or [`EntityAspect::ItemFrameRotation`] when a part was
/// placed without one (the part screen is a gap) or an unknown name was saved.
fn entity_aspect(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> EntityAspect {
    let Some(entity) = host.block_entity(level, pos) else {
        return EntityAspect::ItemFrameRotation;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => EntityAspect::from_name(&name.to_string_lossy())
            .unwrap_or(EntityAspect::ItemFrameRotation),
        _ => EntityAspect::ItemFrameRotation,
    }
}

/// The aspect of the Audio Reader on `face` of the cable at `pos`: the saved
/// `aspect_<face>` name, or [`AudioAspect::DEFAULT`] (`harp`) when a part was
/// placed without one (the part screen is a gap) or an unknown name was saved.
fn audio_aspect(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> AudioAspect {
    let Some(entity) = host.block_entity(level, pos) else {
        return AudioAspect::DEFAULT;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => {
            AudioAspect::from_name(&name.to_string_lossy()).unwrap_or(AudioAspect::DEFAULT)
        }
        _ => AudioAspect::DEFAULT,
    }
}

/// The aspect of the Audio Writer on `face` of the cable at `pos`: the saved
/// `aspect_<face>` name (`sound` or an instrument), or
/// [`AudioWriterAspect::DEFAULT`] (`harp`) when a part was placed without one
/// or an unknown name was saved.
fn audio_writer_aspect(
    host: &dyn Host,
    level: LevelRef,
    pos: Pos,
    face: usize,
) -> AudioWriterAspect {
    let Some(entity) = host.block_entity(level, pos) else {
        return AudioWriterAspect::DEFAULT;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => AudioWriterAspect::from_name(&name.to_string_lossy())
            .unwrap_or(AudioWriterAspect::DEFAULT),
        _ => AudioWriterAspect::DEFAULT,
    }
}

/// The first touching Variable Store's string at `pos` (a writer's cable): the
/// exact typed input a string-aspect writer resolves. Only a store touching
/// this cable counts, and only a non-empty string carries a sound id - the
/// per-part typed channel minimum (strings have no redstone level).
fn touching_store_string(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<String> {
    neighbours(pos).into_iter().find_map(|target| {
        if !is_store(host, level, target) {
            return None;
        }
        let value = typed_at(host, level, target)?;
        audio_sound_from_input(&value).map(str::to_owned)
    })
}

/// The aspect of the Network Reader on `face` of the cable at `pos`: the saved
/// `aspect_<face>` name, or [`NetworkAspect::Cables`] when a part was placed
/// without one (the part screen is a gap) or an unknown name was saved.
fn network_aspect(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> NetworkAspect {
    let Some(entity) = host.block_entity(level, pos) else {
        return NetworkAspect::Cables;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => {
            NetworkAspect::from_name(&name.to_string_lossy()).unwrap_or(NetworkAspect::Cables)
        }
        _ => NetworkAspect::Cables,
    }
}

/// The exact Network Reader reading on `face` of the cable at `pos`: the size
/// of the connected cable network the cable belongs to (upstream's
/// `network.getElements().size()`, where a cable is this port's only network
/// element). The same [`collect_network`] walk the level tick recomputes, with
/// the same [`MAX_NETWORK`] safety cap.
fn network_size_at(host: &dyn Host, level: LevelRef, pos: Pos) -> usize {
    collect_network(pos, |p| is_cable(host, level, p), MAX_NETWORK).len()
}

/// The aspect of the Extra-Dimensional Reader on `face` of the cable at `pos`:
/// the saved `aspect_<face>` name, or [`ExtraDimensionalAspect::PlayerCount`]
/// when a part was placed without one (the part screen is a gap) or an unknown
/// name was saved.
fn extra_dimensional_aspect(
    host: &dyn Host,
    level: LevelRef,
    pos: Pos,
    face: usize,
) -> ExtraDimensionalAspect {
    let Some(entity) = host.block_entity(level, pos) else {
        return ExtraDimensionalAspect::PlayerCount;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => ExtraDimensionalAspect::from_name(&name.to_string_lossy())
            .unwrap_or(ExtraDimensionalAspect::PlayerCount),
        _ => ExtraDimensionalAspect::PlayerCount,
    }
}

/// The aspect of the Effect Writer on `face` of the cable at `pos`: the saved
/// `aspect_<face>` name, or [`EffectAspect::Speed`] when a part was placed
/// without one (the part screen is a gap) or an unknown name was saved.
fn effect_aspect(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> EffectAspect {
    let Some(entity) = host.block_entity(level, pos) else {
        return EffectAspect::Speed;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(&aspect_tag(face)) {
        Some(Tag::String(name)) => {
            EffectAspect::from_name(&name.to_string_lossy()).unwrap_or(EffectAspect::Speed)
        }
        _ => EffectAspect::Speed,
    }
}

/// The first living entity in the block cell `cell`, if any: the target an
/// effect writer applies to and reads back from.
fn living_at(host: &dyn Host, level: LevelRef, cell: Pos) -> Option<LivingRef> {
    let [x, y, z] = cell;
    let min = [f64::from(x), f64::from(y), f64::from(z)];
    let max = [f64::from(x) + 1.0, f64::from(y) + 1.0, f64::from(z) + 1.0];
    level
        .entities_in(host, min, max)?
        .into_iter()
        .find_map(|entity| host.living(entity))
}

/// Apply the Effect Writer's aspect on `face` with the channel's duration:
/// the living entity in the target cell gets the effect (channel 0 applies
/// nothing, the effect then runs out on its own).
fn apply_effect_writer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    channel: u8,
) {
    let Some(duration) = effect_duration(channel) else {
        return;
    };
    let aspect = effect_aspect(&*host, level, pos, face);
    let Some(key) = host.effect_key(aspect.effect_id()) else {
        return;
    };
    let Some(living) = living_at(&*host, level, neighbours(pos)[face]) else {
        return;
    };
    let active = ActiveEffect::new(key, duration, 0, false, true, true);
    living.add_effect(host, &active);
}

/// Apply the Inventory Writer on `face` with the cable's channel. Insert keeps
/// the container on the face at the channel's count of the carried menril
/// chunk (channel 0 inserts nothing - the differential's empty side, and a
/// container already at or above the count is left alone). Extract takes the
/// channel's count out of the container once per applied channel value, so a
/// settled channel does not drain a refilled chest; a saved slot selector
/// narrows either operation to one addressed slot (the pin's indexed `insert`/
/// `extract`).
fn apply_inventory_writer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    channel: u8,
) {
    let target = neighbours(pos)[face];
    let side = Direction::ALL[face].opposite();
    let Some(resource) = inventory_writer_resource(&*host) else {
        return;
    };
    match inventory_writer_direction(&*host, level, pos, face) {
        InventoryDirection::Insert => {
            // A saved slot selector narrows the top-up to one slot: the
            // shortfall and the indexed insert are that slot's, the
            // whole-handler pair (insert_any) otherwise.
            let slot = inventory_writer_slot(&*host, level, pos, face);
            let amount = match slot {
                Some(slot) => {
                    let present =
                        inventory_slot_count(&mut *host, level, target, side, &resource, slot);
                    inventory_insert_slot_amount(channel, present)
                }
                None => {
                    let present =
                        inventory_resource_count(&mut *host, level, target, side, &resource);
                    inventory_insert_amount(channel, present)
                }
            };
            match slot {
                Some(slot) => {
                    insert_into_inventory_slot(host, level, target, side, &resource, slot, amount)
                }
                None => insert_into_inventory(host, level, target, side, &resource, amount),
            };
        }
        InventoryDirection::Extract => {
            let applied = saved_byte(&*host, level, pos, &inventory_applied_tag(face)).unwrap_or(0);
            if applied == channel {
                return;
            }
            // A saved slot selector narrows the pull to one slot: the present
            // count and the indexed extract are that slot's, the whole-handler
            // pair (extract_any) otherwise.
            let slot = inventory_writer_slot(&*host, level, pos, face);
            let amount = match slot {
                Some(slot) => {
                    let present =
                        inventory_slot_count(&mut *host, level, target, side, &resource, slot);
                    inventory_extract_slot_amount(channel, present)
                }
                None => {
                    let present =
                        inventory_resource_count(&mut *host, level, target, side, &resource);
                    inventory_extract_amount(channel, present)
                }
            };
            let pulled = match slot {
                Some(slot) => {
                    extract_from_inventory_slot(host, level, target, side, &resource, slot, amount)
                }
                None => extract_from_inventory(host, level, target, side, &resource, amount),
            };
            let recorded = inventory_extract_readout(pulled);
            let _ = write_saved_byte(host, level, pos, &inventory_extracted_tag(face), recorded);
            let _ = write_saved_byte(host, level, pos, &inventory_applied_tag(face), channel);
        }
    }
}

/// Apply the Machine Writer on `face` with the cable's channel: the energy
/// storage on the face is topped up to the channel's FE count through the
/// pin's `ENERGY` handler in a transaction (channel 0 writes nothing - the
/// differential's empty side, and a storage already at or above the count is
/// left alone). The `info` read-back is the storage's live stored FE.
fn apply_machine_writer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    channel: u8,
) {
    let target = neighbours(pos)[face];
    let side = Direction::ALL[face].opposite();
    let Some(handler) = level.capability(&mut *host, &ENERGY, target, Some(side)) else {
        return;
    };
    let present = handler.amount(&mut *host);
    let amount = energy_insert_amount(channel, present);
    if amount == 0 {
        return;
    }
    let _ = host.transaction(|h, tx| Ok::<u32, ()>(handler.insert(h, tx, amount)));
}

/// Apply the Entity Writer on `face` with the cable's channel: every item
/// frame in the block on the face is turned to the channel's rotation
/// ([`entity_written_rotation`] - vanilla's eight positions, wrapped), through
/// the pin's `EntityRef::set_item_frame_rotation`. A frame already at that
/// rotation is left alone (vanilla's own set would be a no-op, but the read
/// keeps the tick from dirtying the entity). Upstream's `PartTypeEntityWriter`
/// registers no aspects at 1.38.2, so this is the port's write half of the
/// Entity Reader's item-frame family: a cell can hold one frame per wall, and
/// every one of them is an entity in the block the part's face targets.
fn apply_entity_writer(host: &mut dyn ServerHost, pos: Pos, face: usize, channel: u8) {
    let rotation = entity_written_rotation(channel);
    let target = neighbours(pos)[face];
    let dimension = host.dimension();
    let Some(ids) = with_state(|state| state.frames.get(&(dimension, target)).cloned()) else {
        return;
    };
    for id in ids.iter().rev() {
        let Some(entity) = host.entity(*id) else {
            continue;
        };
        if entity.block_position(&*host) != Some(target) {
            continue;
        }
        let Some(kind) = entity.kind(&*host) else {
            continue;
        };
        if !ITEM_FRAME_IDS.contains(&kind.id(&*host).as_str()) {
            continue;
        }
        let Some(nbt) = entity.nbt(&mut *host) else {
            continue;
        };
        if frame_rotation(&Tag::Compound(nbt)) == rotation {
            continue;
        }
        let _ = entity.set_item_frame_rotation(&mut *host, rotation);
    }
}

/// Apply the Audio Writer on `face` with the cable's channel: an instrument
/// aspect plays its note-block instrument at the channel note (0..24) through
/// the pin's `LevelWriteHost::play_sound`; the string `sound` aspect resolves
/// its exact sound id from the touching Variable Store's string (the per-part
/// typed channel minimum) and plays that sound id. Both record the play where
/// the Audio Reader reads plays. Upstream constructs a `NoteBlockEvent.Play`
/// for its instrument and note and posts it (its own receiver records it),
/// then plays the sound; a mod cannot post that hook, so the port writes the
/// same remembered plays the hook feeds. A play already written on that face
/// is not re-recorded or re-played (`written`), so a settled value does not
/// flood the memory.
fn apply_audio_writer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    channel: u8,
) {
    let aspect = audio_writer_aspect(host, level, pos, face);
    let target = neighbours(pos)[face];
    let dimension = host.dimension();
    let at = [
        f64::from(target[0]) + 0.5,
        f64::from(target[1]) + 0.5,
        f64::from(target[2]) + 0.5,
    ];
    match aspect {
        AudioWriterAspect::Instrument(instrument) => {
            let note = i32::from(channel);
            let Some(play) = audio_written_play(instrument, target, note) else {
                return;
            };
            let written = WrittenAudio::Instrument(instrument.name(), play.note);
            let changed = with_state(|state| {
                let key = (dimension, pos, face);
                if state.written.get(&key) == Some(&written) {
                    return false;
                }
                state.written.insert(key, written);
                if state.plays.len() >= MAX_REMEMBERED_PLAYS {
                    state.plays.pop_front();
                }
                state.plays.push_back((dimension, play));
                true
            });
            if !changed {
                return;
            }
            if let Some(sound) = audio_note_sound(instrument) {
                let _ = level.play_sound(
                    host,
                    &sound,
                    at,
                    SoundSource::Records,
                    3.0,
                    audio_pitch(note),
                );
            }
        }
        AudioWriterAspect::Sound => {
            let Some(sound) = touching_store_string(host, level, pos) else {
                return;
            };
            let written = WrittenAudio::Sound(sound.clone());
            let play = audio_written_sound(&sound, target);
            let changed = with_state(|state| {
                let key = (dimension, pos, face);
                if state.written.get(&key) == Some(&written) {
                    return false;
                }
                state.written.insert(key, written);
                if let Some(play) = play {
                    if state.plays.len() >= MAX_REMEMBERED_PLAYS {
                        state.plays.pop_front();
                    }
                    state.plays.push_back((dimension, play));
                }
                true
            });
            if !changed {
                return;
            }
            let _ = level.play_sound(host, &sound, at, SoundSource::Records, 3.0, 1.0);
        }
    }
}

/// The exact Audio Reader reading on `face` of the cable at `pos`: the newest
/// remembered play of the face's instrument within upstream's range of the
/// block the face targets, or -1. Plays are filtered to this level's dimension
/// first (upstream compares dimension types), newest first for the runtime.
fn audio_note_at(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> i32 {
    let target = neighbours(pos)[face];
    let aspect = audio_aspect(host, level, pos, face);
    let dimension = level.dimension().id(host).unwrap_or_default();
    let plays: Vec<NotePlay> = with_state(|state| {
        state
            .plays
            .iter()
            .rev()
            .filter(|(played, _)| *played == dimension.as_str())
            .map(|(_, play)| *play)
            .collect()
    });
    audio_reading(aspect, &plays, target)
}

/// `note_block_play`: remember each note a note block plays, for the Audio
/// Reader aspects. Upstream's `NoteBlockEventReceiver` keeps one server
/// tick's events per instrument; the port keeps the newest
/// [`MAX_REMEMBERED_PLAYS`] so the value survives long enough for the cable's
/// recompute to read it back (the one-tick window is recorded in notes.md).
pub(crate) fn on_note_block_play(event: &mut NoteBlockPlayEvent<'_>) {
    let Some(instrument) = instrument_index(*event.instrument) else {
        return;
    };
    let dimension = event.dimension.key().id();
    let play = NotePlay {
        instrument,
        pos: [event.pos.x, event.pos.y, event.pos.z],
        note: event.note,
    };
    with_state(|state| {
        if state.plays.len() >= MAX_REMEMBERED_PLAYS {
            state.plays.pop_front();
        }
        state.plays.push_back((dimension, play));
    });
}

/// The index of an SDK note instrument in [`AUDIO_INSTRUMENTS`]: both are the
/// `instrument` property's declaration order. `None` for an instrument this
/// port's list does not know.
fn instrument_index(instrument: mod_api::NoteInstrument) -> Option<u8> {
    mod_api::NoteInstrument::ALL
        .iter()
        .position(|known| *known == instrument)
        .and_then(|index| u8::try_from(index).ok())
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

/// The exact Machine Reader reading for `aspect` at `target` through `side`:
/// the amount/capacity route for the value aspects, and for the role
/// booleans (`applicable`/`caninsert`/`canextract`, slice 18) handler
/// presence plus simulated 1-FE insert/extract probes. A probe runs inside
/// a transaction aborted with `Err`, so it changes nothing - upstream's
/// simulate semantics exactly.
fn machine_reading_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: Pos,
    side: Direction,
    aspect: MachineAspect,
) -> u64 {
    match aspect {
        MachineAspect::Applicable | MachineAspect::CanInsert | MachineAspect::CanExtract => {
            let Some(handler) = level.capability(&mut *host, &ENERGY, target, Some(side)) else {
                return energy_role_reading(aspect, false, false, false);
            };
            let can_insert = {
                let cell = std::cell::Cell::new(0u32);
                let _ = host.transaction(|h, tx| {
                    cell.set(handler.insert(h, tx, 1));
                    Err::<u32, ()>(())
                });
                cell.get() == 1
            };
            let can_extract = {
                let cell = std::cell::Cell::new(0u32);
                let _ = host.transaction(|h, tx| {
                    cell.set(handler.extract(h, tx, 1));
                    Err::<u32, ()>(())
                });
                cell.get() == 1
            };
            energy_role_reading(aspect, true, can_insert, can_extract)
        }
        _ => {
            let (stored, capacity) = energy_at(host, level, target, side);
            machine_reading(aspect, stored, capacity)
        }
    }
}

/// The item frame ids upstream's `entity instanceof ItemFrame` selector
/// accepts: a glow item frame is an item frame subclass.
const ITEM_FRAME_IDS: [&str; 2] = ["minecraft:item_frame", "minecraft:glow_item_frame"];

/// The rotation a frame's saved compound reports for a part on `face`:
/// `Some(rotation)` only when the frame's `Facing` names the part's face (the
/// frame hangs on the part's own block, as upstream's yaw test selects it:
/// `Direction.fromYRot(itemFrame.yRotO) == targetSide.getOpposite()`), with
/// `ItemRotation` taken modulo 8 into vanilla's 0..7 domain (an absent tag
/// reads 0, Java's default).
/// The rotation a frame's saved compound reports, modulo 8: vanilla's
/// `ItemFrame` rotation domain 0..7 (an absent tag reads 0, Java's default; a
/// saved negative one wraps, Java's `%` corrected by vanilla's own `+ 8`).
fn frame_rotation(data: &Tag) -> u8 {
    let Some(Tag::Byte(rotation)) = data.get("ItemRotation") else {
        return 0;
    };
    rotation.rem_euclid(8).unsigned_abs()
}

/// The rotation a frame's saved compound reports for a part on `face`:
/// `Some(rotation)` only when the frame's `Facing` names the part's face (the
/// frame hangs on the part's own block, as upstream's yaw test selects it:
/// `Direction.fromYRot(itemFrame.yRotO) == targetSide.getOpposite()`), with
/// the rotation taken modulo 8 into vanilla's 0..7 domain.
fn frame_rotation_from_nbt(data: &Tag, face: usize) -> Option<u8> {
    match data.get("Facing") {
        Some(Tag::Byte(facing)) if *facing == face as i8 => Some(frame_rotation(data)),
        _ => None,
    }
}

/// The item frame in the block `face` targets and the rotation it saves, as
/// upstream's `PROP_GET_ITEMFRAME`: the item frame of the target cell whose
/// `Facing` names the part's face normal, then its `ItemRotation` (0..7; 0
/// when no frame matches). Fixed frames included: upstream never checks
/// `isFixed` for this aspect.
///
/// The frame is found through the join registry, not `entities_in` (which
/// leaves hanging entities out at this pin): the stored id is resolved to a
/// handle and validated (same cell, still an item frame) so a removed or
/// reused id reads as an empty cell.
fn item_frame_rotation_at(host: &mut dyn ServerHost, pos: Pos, face: usize) -> u8 {
    let target = neighbours(pos)[face];
    let dimension = host.dimension();
    let Some(ids) = with_state(|state| state.frames.get(&(dimension, target)).cloned()) else {
        return 0;
    };
    for id in ids.iter().rev() {
        let Some(entity) = host.entity(*id) else {
            continue;
        };
        if entity.block_position(&*host) != Some(target) {
            continue;
        }
        let Some(kind) = entity.kind(&*host) else {
            continue;
        };
        if !ITEM_FRAME_IDS.contains(&kind.id(&*host).as_str()) {
            continue;
        }
        // `EntityRef::nbt` takes the mutable host; no borrow of it outlives
        // this call.
        let Some(nbt) = entity.nbt(&mut *host) else {
            continue;
        };
        if let Some(rotation) = frame_rotation_from_nbt(&Tag::Compound(nbt), face) {
            return rotation;
        }
    }
    0
}

/// An entity joined the level: remember an item frame by dimension and cell
/// (see [`State::frames`]). It only hears; the join proceeds.
pub(crate) fn on_entity_join_level(
    host: &mut dyn ServerHost,
    event: &mod_api::EntityJoinLevelEvent<'_>,
) -> Flow {
    if ITEM_FRAME_IDS.contains(&event.kind) {
        let cell = event.pos.map(|value| value.floor() as i32);
        let dimension = host.dimension();
        with_state(|state| {
            let frames = state.frames.entry((dimension, cell)).or_default();
            frames.retain(|known| *known != event.entity);
            frames.push(event.entity);
            // Only the newest few matter: a cell holds at most a frame per face,
            // and re-summons replace older ones.
            if frames.len() > 8 {
                frames.remove(0);
            }
        });
    }
    Flow::Continue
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

/// Write an Energy Battery's charge back into its saved compound; false when
/// it has no block entity or the write is refused. Never called during the
/// block entity's own tick, so the write survives.
fn set_battery_energy(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, energy: i32) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut entries = Compound::new();
    entries.insert(ENERGY_TAG.into(), Tag::Int(energy));
    entity.merge_data(host, entries).unwrap_or(false)
}

/// Push up to `energy` FE into the six neighbours of `pos` and answer how much
/// they accepted: upstream's `EnergyHelpers.fillNeigbours` asks each
/// neighbour's `ENERGY` handler on the side facing back, in face order, until
/// the energy runs out (`EnergyHelpers.java:80-90`).
fn fill_energy_neighbours(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    energy: u32,
) -> u32 {
    let mut left = energy;
    for (face, target) in neighbours(pos).into_iter().enumerate() {
        if left == 0 {
            break;
        }
        let side = Direction::ALL[face].opposite();
        let Some(handler) = level.capability(&mut *host, &ENERGY, target, Some(side)) else {
            continue;
        };
        let moved = host
            .transaction(|host, tx| Ok::<u32, ()>(handler.insert(host, tx, left)))
            .unwrap_or(0);
        left -= moved.min(left);
    }
    energy - left
}

/// One Energy Battery auto-export, upstream's `BlockEntityEnergyBattery.Ticker`:
/// a battery that has charge and is powered by a neighbour signal pushes one
/// tick's rate at its neighbours and loses exactly what they accepted. Runs at
/// the level tick's end, where the block entity is back in the world.
fn export_battery_energy(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    if !level.has_neighbor_signal(&*host, pos) {
        return;
    }
    let stored = battery_energy_at(&*host, level, pos).min(BATTERY_CAPACITY as u32) as i32;
    let want = battery_export_amount(stored, BATTERY_CAPACITY, true);
    if want <= 0 {
        return;
    }
    let moved = fill_energy_neighbours(host, level, pos, want as u32);
    if moved > 0 {
        let _ = set_battery_energy(host, level, pos, stored - moved as i32);
    }
}

/// The Energy Battery's item, resolved once in `register`: `block_drops` has a
/// read-only level host, so it cannot look the item up there.
static BATTERY_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Remember the Energy Battery's item for the drop that carries its charge.
pub(crate) fn remember_battery_item(item: ItemKey) {
    let _ = BATTERY_ITEM.set(item);
}

/// The `minecraft:block_entity_data` payload for a placed block entity type:
/// the saved compound tagged with its own type id, which is how vanilla's
/// `TypedEntityData.loadInto` decides it applies.
fn typed_payload(saved: &Compound, type_id: &str) -> Compound {
    let mut payload = saved.clone();
    payload.insert("id".into(), Tag::String(type_id.into()));
    payload
}

/// A broken Energy Battery keeps its charge on its item, upstream's
/// `copy_energy_battery_data` loot function: the drop's stack carries the
/// battery's saved `energy` as vanilla's `minecraft:block_entity_data`, which
/// vanilla's placement merges back into the new block entity (the tank's
/// proven route in `rftoolsutility`). An empty battery's item carries nothing.
pub(crate) fn on_block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
    if level.state_block(event.state) != Some(BATTERY) {
        return Flow::Continue;
    }
    let Some(entity) = event.block_entity else {
        return Flow::Continue;
    };
    let Some(saved) = level.block_entity_data(entity) else {
        return Flow::Continue;
    };
    let stored = match Tag::Compound(saved).get(ENERGY_TAG) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    let Some(kept) = battery_carried_energy(stored, BATTERY_CAPACITY) else {
        return Flow::Continue;
    };
    let Some(item) = BATTERY_ITEM.get() else {
        return Flow::Continue;
    };
    let mut body = Compound::new();
    body.insert(ENERGY_TAG.into(), Tag::Int(kept));
    let mut patch = Compound::new();
    patch.insert(
        BLOCK_ENTITY_DATA_TAG.into(),
        Tag::Compound(typed_payload(&body, BATTERY_TYPE_ID)),
    );
    for drop in event.drops.iter_mut() {
        if drop.stack.item() == *item {
            let _ = drop.stack.apply_components(&patch);
        }
    }
    Flow::Continue
}

/// A placed Energy Battery keeps the charge its item carried, clamped to the
/// declared buffer (a payload from a denser stack or another build cannot
/// exceed this block's capacity).
pub(crate) fn on_battery_placed_by(
    host: &mut dyn ServerHost,
    event: &mut OnBlockPlacedByEvent<'_>,
) {
    let Some(player) = event.placer else {
        return;
    };
    let Some(level) = player.level(&*host) else {
        return;
    };
    let pos = event.pos;
    if !is_battery(&*host, level, pos) {
        return;
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let data = Tag::Compound(entity.data(&*host).unwrap_or_default());
    let saved = match data.get(ENERGY_TAG) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    let restored = battery_restored_energy(saved, BATTERY_CAPACITY);
    if restored != saved {
        let _ = set_battery_energy(host, level, pos, restored);
    }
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

/// The Squeezer's tank in its saved compound: the pin tank's `fluids` list
/// (one entry, the AA write_tank shape the FLUIDS capability reads).
const SQUEEZER_FLUIDS_TAG: &str = "fluids";
const SQUEEZER_FLUID_TAG: &str = "Fluid";
const SQUEEZER_AMOUNT_TAG: &str = "Amount";

/// The Squeezer's declared fluid tank (upstream's `SingleUseTank(1000)`):
/// one 1000 mB tank every face reaches, filled only from inside (nothing may
/// fill it from outside), drainable from every face - the shape a facing
/// Fluid Reader reads.
pub(crate) fn declare_squeezer_fluids(r: &mut dyn Registrar, block: &BlockKey) {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![SQUEEZER_TANK_CAPACITY_MB as i32];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.outputs = vec![0];
    r.block_fluids(block, tanks);
}

/// Whether the block at `pos` is a Squeezer.
fn is_squeezer(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == SQUEEZER)
}

/// The fluid identity and millibuckets in the pin tank's `fluids` list from a
/// block entity's saved compound (the shared Squeezer / Drying Basin shape).
fn saved_tank_fluid_mb(data: &Tag) -> (ProcessFluid, i32) {
    match data.get(SQUEEZER_FLUIDS_TAG) {
        Some(Tag::List(entries)) => match entries.first() {
            Some(Tag::Compound(fields)) => {
                let fluid = match fields.get(&SQUEEZER_FLUID_TAG.into()) {
                    Some(Tag::String(id)) => {
                        ProcessFluid::from_id(&id.to_string_lossy()).unwrap_or(ProcessFluid::Empty)
                    }
                    _ => ProcessFluid::Empty,
                };
                let amount = match fields.get(&SQUEEZER_AMOUNT_TAG.into()) {
                    Some(Tag::Int(amount)) => *amount,
                    _ => 0,
                };
                (fluid, amount)
            }
            _ => (ProcessFluid::Empty, 0),
        },
        _ => (ProcessFluid::Empty, 0),
    }
}

/// The pin tank's saved fluid id for a tank with `fluid` and `mb` (empty
/// writes `minecraft:empty`, as the slice-15 menril shape did).
fn saved_tank_fluid_id(fluid: ProcessFluid, mb: i32) -> &'static str {
    if mb <= 0 || fluid == ProcessFluid::Empty {
        "minecraft:empty"
    } else {
        fluid.id()
    }
}

/// The Squeezer at `pos` as saved in its block entity (its fluid identity and
/// amount in the pin tank's `fluids` list; see `runtime::SqueezerTank`).
fn squeezer_at(host: &dyn Host, level: LevelRef, pos: Pos) -> SqueezerTank {
    let Some(entity) = host.block_entity(level, pos) else {
        return SqueezerTank::default();
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    let (fluid, mb) = saved_tank_fluid_mb(&data);
    SqueezerTank::load_fluid(fluid, mb)
}

/// Save a Squeezer's tank into its block entity in the pin tank shape;
/// false when it has no block entity or the write is refused.
fn set_squeezer(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, tank: SqueezerTank) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mb = tank.amount_mb() as i32;
    let mut entry = Compound::new();
    entry.insert(
        SQUEEZER_FLUID_TAG.into(),
        Tag::String(saved_tank_fluid_id(tank.fluid(), mb).into()),
    );
    entry.insert(SQUEEZER_AMOUNT_TAG.into(), Tag::Int(mb));
    let mut data = Compound::new();
    data.insert(
        SQUEEZER_FLUIDS_TAG.into(),
        Tag::List(vec![Tag::Compound(entry)]),
    );
    entity.merge_data(host, data).unwrap_or(false)
}

/// A Squeezer's readout, as `info` and the squeeze actions report it.
fn squeezer_line(pos: Pos, tank: SqueezerTank) -> String {
    let [x, y, z] = pos;
    format!(
        "Squeezer at {x},{y},{z}: {} {}",
        tank.fluid().id(),
        tank.amount_mb()
    )
}

/// A Drying Basin's saved progress and output tags, beside its pin tank.
const BASIN_PROGRESS_TAG: &str = "drying_progress";
const BASIN_OUTPUT_TAG: &str = "drying_output";
const BASIN_OUTPUT_ITEM_TAG: &str = "drying_output_item";

/// The Drying Basin's declared fluid tank (upstream's `SingleUseTank(1000)`
/// drained by its recipe): one 1000 mB tank every face reaches, filled from
/// outside and drainable - the inverse of the Squeezer's outputs-only tank.
pub(crate) fn declare_basin_fluids(r: &mut dyn Registrar, block: &BlockKey) {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![DRYING_BASIN_TANK_CAPACITY_MB as i32];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = vec![0];
    r.block_fluids(block, tanks);
}

/// Whether the block at `pos` is a Drying Basin.
fn is_basin(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == BASIN)
}

/// The Drying Basin at `pos` as saved in its block entity (its fluid tank in
/// the pin `fluids` list, its progress and output; see `runtime::DryingBasin`).
fn basin_at(host: &dyn Host, level: LevelRef, pos: Pos) -> DryingBasin {
    let Some(entity) = host.block_entity(level, pos) else {
        return DryingBasin::default();
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    let (fluid, mb) = saved_tank_fluid_mb(&data);
    let int_at = |tag: &str| match data.get(tag) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    let output_item: Option<String> = if int_at(BASIN_OUTPUT_TAG) > 0 {
        match data.get(BASIN_OUTPUT_ITEM_TAG) {
            Some(Tag::String(item)) => {
                let id = item.to_string_lossy();
                if id.is_empty() {
                    Some(CRYSTALIZED_MENRIL_BLOCK_ID.to_owned())
                } else {
                    Some(id)
                }
            }
            _ => Some(CRYSTALIZED_MENRIL_BLOCK_ID.to_owned()),
        }
    } else {
        None
    };
    DryingBasin::load_fluid(
        fluid,
        mb,
        int_at(BASIN_PROGRESS_TAG),
        output_item.as_deref(),
    )
}

/// Save a Drying Basin's state into its block entity (the pin tank list plus
/// its progress/output tags); false when it has no block entity or the write
/// is refused. Never called during the block entity's own tick.
fn set_basin(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, basin: DryingBasin) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mb = basin.amount_mb() as i32;
    let mut entry = Compound::new();
    entry.insert(
        SQUEEZER_FLUID_TAG.into(),
        Tag::String(saved_tank_fluid_id(basin.fluid(), mb).into()),
    );
    entry.insert(SQUEEZER_AMOUNT_TAG.into(), Tag::Int(mb));
    let mut data = Tag::Compound(entity.data(host).unwrap_or_default());
    let Tag::Compound(entries) = &mut data else {
        return false;
    };
    entries.insert(
        SQUEEZER_FLUIDS_TAG.into(),
        Tag::List(vec![Tag::Compound(entry)]),
    );
    entries.insert(BASIN_PROGRESS_TAG.into(), Tag::Int(basin.progress() as i32));
    entries.insert(BASIN_OUTPUT_TAG.into(), Tag::Int(basin.output() as i32));
    entries.insert(
        BASIN_OUTPUT_ITEM_TAG.into(),
        Tag::String(basin.output_item().unwrap_or("").into()),
    );
    let Tag::Compound(entries) = data else {
        return false;
    };
    entity.merge_data(host, entries).unwrap_or(false)
}

/// A Drying Basin's readout, as `info` and the dry command report it.
fn basin_line(pos: Pos, basin: DryingBasin) -> String {
    let [x, y, z] = pos;
    let item = basin.output_item().unwrap_or("none");
    format!(
        "Drying Basin at {x},{y},{z}: {} {} progress {} output {item} {}",
        basin.fluid().id(),
        basin.amount_mb(),
        basin.progress(),
        basin.output()
    )
}

/// A mechanical machine's saved progress/input/output tags, beside its
/// declared energy buffer (`energy`) and pin tank (`fluids`) storage.
const MECH_PROGRESS_TAG: &str = "mech_progress";
const MECH_INPUT_ITEM_TAG: &str = "mech_input_item";
const MECH_INPUT_TAG: &str = "mech_input";
const MECH_OUTPUT_ITEM_TAG: &str = "mech_output_item";
const MECH_OUTPUT_TAG: &str = "mech_output";

/// The mechanical machines' declared energy buffer (upstream configs:
/// capacity 100000, receive-only - `canExtract` false, `extractEnergy` 0):
/// a fill limited only by the room, every face receives, no face drains.
pub(crate) fn declare_mech_energy(r: &mut dyn Registrar, block: &BlockKey) {
    r.block_energy(
        block,
        ModEnergyBuffer {
            capacity: MECH_ENERGY_CAPACITY,
            max_insert: MECH_ENERGY_CAPACITY,
            max_extract: 0,
            insert_faces: [true; 6],
            extract_faces: [false; 6],
        },
    );
}

/// The mechanical squeezer's declared tank (upstream's 100 x bucket
/// SingleUseTank): filled only from inside, drainable - the slice 15 shape
/// at 100x the capacity.
pub(crate) fn declare_mech_squeezer_fluids(r: &mut dyn Registrar, block: &BlockKey) {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![MECH_SQUEEZER_TANK_CAPACITY_MB as i32];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.outputs = vec![0];
    r.block_fluids(block, tanks);
}

/// The mechanical drying basin's declared input tank: one bucket, filled
/// from outside and drained by the recipe (the slice 16 basin shape;
/// upstream's separate 100x output tank carries no output fluid here).
pub(crate) fn declare_mech_basin_fluids(r: &mut dyn Registrar, block: &BlockKey) {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![DRYING_BASIN_TANK_CAPACITY_MB as i32];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = vec![0];
    r.block_fluids(block, tanks);
}

/// Whether the block at `pos` is a Mechanical Squeezer.
fn is_mech_squeezer(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == MECHSQUEEZER)
}

/// Whether the block at `pos` is a Mechanical Drying Basin.
fn is_mech_basin(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == MECHBASIN)
}

/// Write `entries` into the block entity at `pos`; false when it has none or
/// the write is refused. Never called during the block entity's own tick.
fn set_mech_entries(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    entries: Vec<(&'static str, Tag)>,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Compound::new();
    for (key, value) in entries {
        data.insert(key.into(), value);
    }
    entity.merge_data(host, data).unwrap_or(false)
}

/// The pin tank's saved list for a mechanical machine with `fluid` and `mb`:
/// the fluid identity is kept even at 0 mB when it is not empty (the drained
/// basin still names the fluid its waiting output came from).
fn mech_fluids_tag(fluid: ProcessFluid, mb: u32) -> Tag {
    let mut entry = Compound::new();
    entry.insert(SQUEEZER_FLUID_TAG.into(), Tag::String(fluid.id().into()));
    entry.insert(SQUEEZER_AMOUNT_TAG.into(), Tag::Int(mb as i32));
    Tag::List(vec![Tag::Compound(entry)])
}

/// The Mechanical Squeezer at `pos` as saved (buffer energy under the pin
/// buffer's `energy` key, fluid in its `fluids` list, progress, input item and
/// count, output chunk item and count).
fn mech_squeezer_at(host: &dyn Host, level: LevelRef, pos: Pos) -> MechanicalSqueezer {
    let Some(entity) = host.block_entity(level, pos) else {
        return MechanicalSqueezer::default();
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    let int_at = |tag: &str| match data.get(tag) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    let string_at = |tag: &str| match data.get(tag) {
        Some(Tag::String(value)) => value.to_string_lossy(),
        _ => String::new(),
    };
    let (fluid, mb) = saved_tank_fluid_mb(&data);
    MechanicalSqueezer::load(MechanicalSqueezerSaved {
        energy: int_at(ENERGY_TAG),
        // An old save wrote a menril-resin amount with no fluid tag.
        fluid: if mb > 0 && fluid == ProcessFluid::Empty {
            ProcessFluid::MenrilResin
        } else {
            fluid
        },
        fluid_mb: mb.max(0) as u32,
        progress: int_at(MECH_PROGRESS_TAG).max(0) as u32,
        input_item: SqueezeInput::from_id(&string_at(MECH_INPUT_ITEM_TAG)).unwrap_or_default(),
        input: int_at(MECH_INPUT_TAG).max(0) as u32,
        output_item: ChunkItem::from_id(&string_at(MECH_OUTPUT_ITEM_TAG)).unwrap_or_default(),
        output_chunks: int_at(MECH_OUTPUT_TAG).max(0) as u32,
    })
}

fn set_mech_squeezer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    machine: MechanicalSqueezer,
) -> bool {
    set_mech_entries(
        host,
        level,
        pos,
        vec![
            (ENERGY_TAG, Tag::Int(machine.energy())),
            (
                SQUEEZER_FLUIDS_TAG,
                mech_fluids_tag(machine.fluid(), machine.fluid_mb()),
            ),
            (MECH_PROGRESS_TAG, Tag::Int(machine.progress() as i32)),
            (
                MECH_INPUT_ITEM_TAG,
                Tag::String(machine.input_item().id().into()),
            ),
            (MECH_INPUT_TAG, Tag::Int(machine.input() as i32)),
            (
                MECH_OUTPUT_ITEM_TAG,
                Tag::String(machine.output_item().id().into()),
            ),
            (MECH_OUTPUT_TAG, Tag::Int(machine.output_chunks() as i32)),
        ],
    )
}

fn mech_squeezer_line(pos: Pos, machine: MechanicalSqueezer) -> String {
    let [x, y, z] = pos;
    let input_item = if machine.input() > 0 {
        machine.input_item().id()
    } else {
        "none"
    };
    let output_item = if machine.output_chunks() > 0 {
        machine.output_item().id()
    } else {
        "none"
    };
    format!(
        "Mechanical Squeezer at {x},{y},{z}: energy {} {} {} progress {}/{} input {input_item} {} output {output_item} {}",
        machine.energy(),
        machine.fluid().id(),
        machine.fluid_mb(),
        machine.progress(),
        machine.input_item().recipe().ticks,
        machine.input(),
        machine.output_chunks()
    )
}

/// The Mechanical Drying Basin at `pos` as saved.
/// (see `mech_squeezer_at` for the storage shape)
fn mech_basin_at(host: &dyn Host, level: LevelRef, pos: Pos) -> MechanicalDryingBasin {
    let Some(entity) = host.block_entity(level, pos) else {
        return MechanicalDryingBasin::default();
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    let int_at = |tag: &str| match data.get(tag) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    let (fluid, mb) = saved_tank_fluid_mb(&data);
    MechanicalDryingBasin::load(MechanicalDryingBasinSaved {
        energy: int_at(ENERGY_TAG),
        // An old save wrote a menril-resin amount with no fluid tag.
        fluid: if mb > 0 && fluid == ProcessFluid::Empty {
            ProcessFluid::MenrilResin
        } else {
            fluid
        },
        fluid_mb: mb.max(0) as u32,
        progress: int_at(MECH_PROGRESS_TAG).max(0) as u32,
        output: int_at(MECH_OUTPUT_TAG).max(0) as u32,
    })
}

fn set_mech_basin(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    basin: MechanicalDryingBasin,
) -> bool {
    set_mech_entries(
        host,
        level,
        pos,
        vec![
            (ENERGY_TAG, Tag::Int(basin.energy())),
            (
                SQUEEZER_FLUIDS_TAG,
                mech_fluids_tag(basin.fluid(), basin.fluid_mb()),
            ),
            (MECH_PROGRESS_TAG, Tag::Int(basin.progress() as i32)),
            (MECH_OUTPUT_TAG, Tag::Int(basin.output() as i32)),
        ],
    )
}

fn mech_basin_line(pos: Pos, basin: MechanicalDryingBasin) -> String {
    let [x, y, z] = pos;
    let item = basin.output_item().unwrap_or("none");
    let ticks = mech_drying_recipe(basin.fluid())
        .map(|recipe| recipe.ticks)
        .unwrap_or(MECH_MAX_DRY_TICKS);
    format!(
        "Mechanical Drying Basin at {x},{y},{z}: energy {} {} {} progress {}/{} output {item} {}",
        basin.energy(),
        basin.fluid().id(),
        basin.fluid_mb(),
        basin.progress(),
        ticks,
        basin.output()
    )
}

/// A placed Mechanical Squeezer gets a block entity for its buffer, tank,
/// progress, input and output.
pub(crate) fn on_mech_squeezer_block_entity(
    _level: LevelSide,
    event: &mut BlockEntityEvent<'_>,
) -> Option<Compound> {
    (event.block == MECHSQUEEZER).then(Compound::new)
}

/// A placed Mechanical Drying Basin gets a block entity for its buffer,
/// tank, progress and output.
pub(crate) fn on_mech_basin_block_entity(
    _level: LevelSide,
    event: &mut BlockEntityEvent<'_>,
) -> Option<Compound> {
    (event.block == MECHBASIN).then(Compound::new)
}

/// One mechanical-machine tick: queue it for the level tick's end.
pub(crate) fn on_mech_block_entity_tick(
    host: &mut dyn ServerHost,
    event: &mut BlockEntityTickEvent<'_>,
) {
    let dimension = host.dimension();
    with_state(|state| state.mechs.insert((dimension, event.pos)));
}

/// The block id at `pos` through a level's read-only host, when known.
fn block_id_at(level: &dyn LevelHost, pos: Pos) -> Option<String> {
    level
        .block_state(pos)
        .and_then(|state| level.state_block(state).map(str::to_owned))
}

/// Slice 20: the Menril Sapling's random tick. On soil it follows vanilla
/// `SaplingBlock` (upstream `BlockMenrilSaplingConfig`): stage 0 advances
/// to stage 1, stage 1 grows the menril tree. The Part always cancels, so
/// the oak-sapling template's own growth never runs in its place; off soil
/// (or without grass-or-dirt under the stump sides, upstream's refusal)
/// the sapling holds.
pub(crate) fn on_sapling_random_tick(
    level: &mut dyn LevelWriteHost,
    event: &mut RandomTickEvent,
) -> Flow {
    if !level
        .state_block(event.state)
        .is_some_and(|id| id == SAPLING)
    {
        return Flow::Continue;
    }
    let pos: Pos = [event.pos.x, event.pos.y, event.pos.z];
    let stage = level
        .state_property(event.state, "stage")
        .and_then(|value| value.parse::<u8>().ok())
        .unwrap_or(0);
    let below = block_id_at(level, [pos[0], pos[1] - 1, pos[2]]);
    let sides_are_soil = [[1, 0], [-1, 0], [0, 1], [0, -1]].iter().all(|[dx, dz]| {
        block_id_at(level, [pos[0] + dx, pos[1] - 1, pos[2] + dz])
            .is_some_and(|id| menril_soil_ok(&id))
    });
    let can_grow = below
        .as_deref()
        .is_some_and(|id| menril_can_grow(id, sides_are_soil));
    match sapling_random_tick(stage, can_grow) {
        SaplingRandomTick::Hold => Flow::Cancel,
        SaplingRandomTick::AdvanceStage => {
            let _ = level.set_block_property(pos, "stage", "1", BlockUpdateFlags::CLIENTS.bits());
            Flow::Cancel
        }
        SaplingRandomTick::GrowTree => {
            grow_menril_tree(level, pos);
            Flow::Cancel
        }
    }
}

/// Write the minimum menril tree over the sapling at `base`: every log
/// cell, then leaves into air cells only (upstream's foliage setter
/// refuses non-air cells the same way).
fn grow_menril_tree(level: &mut dyn LevelWriteHost, base: Pos) {
    let Some(log) = level.block_state_id(&format!("{MENRIL_LOG}[axis=y]")) else {
        return;
    };
    let Some(leaves) = level.block_state_id(LEAVES) else {
        return;
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let tree = menril_tree_at(base);
    for cell in &tree.logs {
        let _ = level.set_block(*cell, log, flags);
    }
    for cell in &tree.leaves {
        let is_air = block_id_at(level, *cell).is_some_and(|id| {
            matches!(
                id.as_str(),
                "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
            )
        });
        if is_air {
            let _ = level.set_block(*cell, leaves, flags);
        }
    }
}

/// Resolve the optional `squeeze` item argument (default `menril_log`) to a
/// canonical item id; `None` for an unknown name.
fn squeeze_item_arg(raw: Option<&str>) -> Option<&'static str> {
    match raw {
        None => Some(MENRIL_LOG_ID),
        Some(name) if name == "menril_log" || name == MENRIL_LOG_ID => Some(MENRIL_LOG_ID),
        Some(name) if name == "popped_chorus_fruit" || name == POPPED_CHORUS_FRUIT_ID => {
            Some(POPPED_CHORUS_FRUIT_ID)
        }
        Some(name) if name == "proto_chorus" || name == PROTO_CHORUS_ID => Some(PROTO_CHORUS_ID),
        _ => None,
    }
}

/// Resolve the optional `dry` fluid argument (default `menril_resin`) to a
/// process fluid; `None` for an unknown name or the empty marker.
fn dry_fluid_arg(raw: Option<&str>) -> Option<ProcessFluid> {
    match raw {
        None => Some(ProcessFluid::MenrilResin),
        Some(name) if name == "menril_resin" || name == MENRIL_RESIN_ID => {
            Some(ProcessFluid::MenrilResin)
        }
        Some(name) if name == "liquid_chorus" || name == LIQUID_CHORUS_ID => {
            Some(ProcessFluid::LiquidChorus)
        }
        _ => None,
    }
}

/// Squeeze `item_id` into the Squeezer at `pos` (upstream's ticker squeezes
/// only into an empty tank; this slice squeezes instantly on the action, the
/// generator-fuel precedent - no dropped-item animation, no neighbour push).
/// The line on success, the refusal reason otherwise.
fn squeeze_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    item_id: &str,
) -> Result<String, String> {
    if squeeze_recipe(item_id).is_none() {
        return Err(format!(
            "Integrated Dynamics: unknown squeeze item: {item_id}"
        ));
    }
    let mut tank = squeezer_at(host, level, pos);
    if !tank.squeeze_item(item_id) {
        return Err("Integrated Dynamics: this Squeezer's tank is not empty".to_owned());
    }
    if set_squeezer(host, level, pos, tank) {
        Ok(squeezer_line(pos, tank))
    } else {
        Err("Integrated Dynamics: the Squeezer could not be squeezed.".to_owned())
    }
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

/// The block-entity key a Machine Writer on `face` is saved under
/// (`machine_writer_<face>`, a byte) - the same encoding and the same state
/// census as the Machine Reader (the writer half of the machine family).
fn machine_writer_tag(face: usize) -> String {
    format!("machine_writer_{}", FACE_NAMES[face])
}

/// The block-entity key an Entity Reader on `face` is saved under
/// (`entity_down` … `entity_east`, a byte) - the same encoding and the same
/// state census as the Machine Reader (slice 31).
fn entity_tag(face: usize) -> String {
    format!("entity_{}", FACE_NAMES[face])
}

/// The block-entity key an Entity Writer on `face` is saved under
/// (`entity_writer_<face>`, a byte) - the same encoding and the same state
/// census as the Entity Reader (the write half of the entity family).
fn entity_writer_tag(face: usize) -> String {
    format!("entity_writer_{}", FACE_NAMES[face])
}

/// The block-entity key a Block Reader on `face` is saved under
/// (`blockreader_down` … `blockreader_east`, a byte) - the same encoding and
/// the same state census as the Machine and Entity Readers (slice 32).
fn blockreader_tag(face: usize) -> String {
    format!("blockreader_{}", FACE_NAMES[face])
}

/// The block-entity key an Audio Reader on `face` is saved under
/// (`audio_down` … `audio_east`, a byte) - the same encoding and the same
/// state census as the Machine, Entity and Block Readers.
fn audio_tag(face: usize) -> String {
    format!("audio_{}", FACE_NAMES[face])
}

/// The block-entity key an Audio Writer on `face` is saved under
/// (`audiowriter_down` … `audiowriter_east`, a byte) - the write half of the
/// Audio family, the same encoding and state census as the Audio Reader.
fn audio_writer_tag(face: usize) -> String {
    format!("audiowriter_{}", FACE_NAMES[face])
}

/// The block-entity key a Network Reader on `face` is saved under
/// (`network_down` … `network_east`, a byte) - the same encoding and the same
/// state census as the other extra readers.
fn network_tag(face: usize) -> String {
    format!("network_{}", FACE_NAMES[face])
}

/// The block-entity key an Extra-Dimensional Reader on `face` is saved under
/// (`extradimensional_down` … `extradimensional_east`, a byte) - the same
/// encoding and the same state census as the other extra readers.
fn extra_dimensional_tag(face: usize) -> String {
    format!("extradimensional_{}", FACE_NAMES[face])
}

/// The block-entity key an Effect Writer on `face` is saved under
/// (`effect_down` … `effect_east`, a byte) - the same encoding and the same
/// state census as the other extra parts.
fn effect_tag(face: usize) -> String {
    format!("effect_{}", FACE_NAMES[face])
}

/// The block-entity key an Inventory Writer on `face` is saved under
/// (`inventory_writer_down` … `inventory_writer_east`, a byte) - the same
/// encoding and the same state census as the other extra parts.
fn inventory_writer_tag(face: usize) -> String {
    format!("inventory_writer_{}", FACE_NAMES[face])
}

/// The block-entity key an Inventory Writer's last pull is saved under
/// (`inventory_extracted_<face>`, a byte): the info line's `extracted:N`.
fn inventory_extracted_tag(face: usize) -> String {
    format!("inventory_extracted_{}", FACE_NAMES[face])
}

/// The block-entity key an Inventory Writer's last applied channel is saved
/// under (`inventory_applied_<face>`, a byte), so one channel value pulls once.
fn inventory_applied_tag(face: usize) -> String {
    format!("inventory_applied_{}", FACE_NAMES[face])
}

/// The block-entity key an Inventory Writer's slot selector is saved under
/// (`inventory_slot_<face>`, a byte): absent means the whole handler
/// (`extract_any`), a saved index addresses one slot (the pin's indexed
/// `extract`).
fn inventory_slot_tag(face: usize) -> String {
    format!("inventory_slot_{}", FACE_NAMES[face])
}

/// Whether the cable at `pos` carries a saved byte flag under `tag`.
fn saved_flag_on(host: &dyn Host, level: LevelRef, pos: Pos, tag: &str) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    matches!(data.get(tag), Some(Tag::Byte(value)) if *value != 0)
}

/// Save (or clear) a byte flag under `tag` in the cable's block entity; false
/// when the cable has no block entity or the write is refused. Never called
/// during the block entity's own tick, so the write survives.
fn write_saved_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    tag: &str,
    on: bool,
) -> bool {
    write_saved_byte(host, level, pos, tag, u8::from(on))
}

/// The saved byte value under `tag` in the cable's block entity (a channel or
/// a pulled count, 0..15); `None` when the key is absent or not a byte.
fn saved_byte(host: &dyn Host, level: LevelRef, pos: Pos, tag: &str) -> Option<u8> {
    let entity = host.block_entity(level, pos)?;
    let data = Tag::Compound(entity.data(host).unwrap_or_default());
    match data.get(tag) {
        Some(Tag::Byte(value)) => u8::try_from(*value).ok(),
        _ => None,
    }
}

/// Save a byte value under `tag` in the cable's block entity; false when the
/// cable has no block entity or the write is refused. Same survival rule as
/// [`write_saved_flag`].
fn write_saved_byte(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    tag: &str,
    value: u8,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Tag::Compound(entity.data(host).unwrap_or_default());
    let Tag::Compound(entries) = &mut data else {
        return false;
    };
    entries.insert(tag.into(), Tag::Byte(i8::try_from(value).unwrap_or(0)));
    let Tag::Compound(entries) = data else {
        return false;
    };
    entity.merge_data(host, entries).unwrap_or(false)
}

/// Remove a saved key from the cable's block entity; false when the cable has
/// no block entity or the write is refused, true when the key is gone (written
/// or already absent). Same survival rule as [`write_saved_byte`].
fn clear_saved_tag(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, tag: &str) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Tag::Compound(entity.data(host).unwrap_or_default());
    let Tag::Compound(entries) = &mut data else {
        return false;
    };
    if entries.remove(&tag.into()).is_none() {
        return true;
    }
    let Tag::Compound(entries) = data else {
        return false;
    };
    // A merge is a union and cannot remove a key (the removed tag would stay
    // and the merge would answer "no change"); a replace writes the payload we
    // built, so the key is really gone.
    entity.replace_data(host, entries).unwrap_or(false)
}

/// Whether the cable at `pos` carries a Machine Reader on `face` (its saved
/// `machine_<face>` byte; see [`machine_tag`]).
fn machine_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    saved_flag_on(host, level, pos, &machine_tag(face))
}

/// Whether the cable at `pos` carries a Machine Writer on `face` (its saved
/// `machine_writer_<face>` byte; see [`machine_writer_tag`]).
fn machine_writer_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    saved_flag_on(host, level, pos, &machine_writer_tag(face))
}

/// Whether the cable at `pos` carries an Entity Reader on `face` (its saved
/// `entity_<face>` byte; see [`entity_tag`]).
fn entity_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    saved_flag_on(host, level, pos, &entity_tag(face))
}

/// Whether the cable at `pos` carries an Entity Writer on `face` (its saved
/// `entity_writer_<face>` byte; see [`entity_writer_tag`]).
fn entity_writer_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    saved_flag_on(host, level, pos, &entity_writer_tag(face))
}

/// Whether the cable at `pos` carries a Block Reader on `face` (its saved
/// `blockreader_<face>` byte; see [`blockreader_tag`]).
fn blockreader_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    saved_flag_on(host, level, pos, &blockreader_tag(face))
}

/// Whether the cable at `pos` carries an Audio Reader on `face` (its saved
/// `audio_<face>` byte; see [`audio_tag`]).
fn audio_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    saved_flag_on(host, level, pos, &audio_tag(face))
}

/// Whether the cable at `pos` carries an Audio Writer on `face` (its saved
/// `audiowriter_<face>` byte; see [`audio_writer_tag`]).
fn audio_writer_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    saved_flag_on(host, level, pos, &audio_writer_tag(face))
}

/// Whether the cable at `pos` carries a Network Reader on `face` (its saved
/// `network_<face>` byte; see [`network_tag`]).
fn network_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    saved_flag_on(host, level, pos, &network_tag(face))
}

/// Whether the cable at `pos` carries an Effect Writer on `face` (its saved
/// `effect_<face>` byte; see [`effect_tag`]).
fn effect_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    saved_flag_on(host, level, pos, &effect_tag(face))
}

/// Whether the cable at `pos` carries an Inventory Writer on `face` (its saved
/// `inventory_writer_<face>` byte; see [`inventory_writer_tag`]).
fn inventory_writer_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    saved_flag_on(host, level, pos, &inventory_writer_tag(face))
}

/// Whether the cable at `pos` carries an Extra-Dimensional Reader on `face`
/// (its saved `extradimensional_<face>` byte; see [`extra_dimensional_tag`]).
fn extra_dimensional_on_face(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    saved_flag_on(host, level, pos, &extra_dimensional_tag(face))
}

/// The same overlay for the saved Extra-Dimensional Readers: a state part on
/// the face wins.
fn with_extra_dimensional_parts(
    host: &dyn Host,
    level: LevelRef,
    pos: Pos,
    parts: PartSlots,
) -> PartSlots {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        if effective.get(face) == Some(Part::None)
            && extra_dimensional_on_face(host, level, pos, face)
        {
            effective = effective.with(face, Part::ExtraDimensionalReader);
        }
    }
    effective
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

/// The same overlay for the saved Machine Writers: a state part on the face
/// wins.
fn with_machine_writer_parts(
    host: &dyn Host,
    level: LevelRef,
    pos: Pos,
    parts: PartSlots,
) -> PartSlots {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        if effective.get(face) == Some(Part::None) && machine_writer_on_face(host, level, pos, face)
        {
            effective = effective.with(face, Part::MachineWriter);
        }
    }
    effective
}

/// The same overlay for the saved Entity Readers (slice 31): a state part on
/// the face wins.
fn with_entity_parts(host: &dyn Host, level: LevelRef, pos: Pos, parts: PartSlots) -> PartSlots {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        if effective.get(face) == Some(Part::None) && entity_on_face(host, level, pos, face) {
            effective = effective.with(face, Part::EntityReader);
        }
    }
    effective
}

/// The same overlay for the saved Entity Writers: a state part on the face
/// wins.
fn with_entity_writer_parts(
    host: &dyn Host,
    level: LevelRef,
    pos: Pos,
    parts: PartSlots,
) -> PartSlots {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        let no_part = effective.get(face) == Some(Part::None);
        if no_part && entity_writer_on_face(host, level, pos, face) {
            effective = effective.with(face, Part::EntityWriter);
        }
    }
    effective
}

/// The same overlay for the saved Block Readers (slice 32): a state part on
/// the face wins.
fn with_blockreader_parts(
    host: &dyn Host,
    level: LevelRef,
    pos: Pos,
    parts: PartSlots,
) -> PartSlots {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        if effective.get(face) == Some(Part::None) && blockreader_on_face(host, level, pos, face) {
            effective = effective.with(face, Part::BlockReader);
        }
    }
    effective
}

/// The same overlay for the saved Audio Readers: a state part on the face
/// wins.
fn with_audio_parts(host: &dyn Host, level: LevelRef, pos: Pos, parts: PartSlots) -> PartSlots {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        if effective.get(face) == Some(Part::None) && audio_on_face(host, level, pos, face) {
            effective = effective.with(face, Part::AudioReader);
        }
    }
    effective
}

/// The same overlay for the saved Audio Writers: a state part on the face
/// wins.
fn with_audio_writer_parts(
    host: &dyn Host,
    level: LevelRef,
    pos: Pos,
    parts: PartSlots,
) -> PartSlots {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        let no_part = effective.get(face) == Some(Part::None);
        if no_part && audio_writer_on_face(host, level, pos, face) {
            effective = effective.with(face, Part::AudioWriter);
        }
    }
    effective
}

/// The same overlay for the saved Network Readers: a state part on the face
/// wins.
fn with_network_parts(host: &dyn Host, level: LevelRef, pos: Pos, parts: PartSlots) -> PartSlots {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        if effective.get(face) == Some(Part::None) && network_on_face(host, level, pos, face) {
            effective = effective.with(face, Part::NetworkReader);
        }
    }
    effective
}

/// The same overlay for the saved Effect Writers: a state part on the face
/// wins.
fn with_effect_parts(host: &dyn Host, level: LevelRef, pos: Pos, parts: PartSlots) -> PartSlots {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        if effective.get(face) == Some(Part::None) && effect_on_face(host, level, pos, face) {
            effective = effective.with(face, Part::EffectWriter);
        }
    }
    effective
}

/// The same overlay for the saved Inventory Writers: a state part on the face
/// wins.
fn with_inventory_writer_parts(
    host: &dyn Host,
    level: LevelRef,
    pos: Pos,
    parts: PartSlots,
) -> PartSlots {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        let no_part = effective.get(face) == Some(Part::None);
        if no_part && inventory_writer_on_face(host, level, pos, face) {
            effective = effective.with(face, Part::InventoryWriter);
        }
    }
    effective
}

/// The parts of the cable at `pos` including its saved Machine, Entity, Block,
/// Audio, Network and Extra-Dimensional Readers and Effect and Machine Writers,
/// or `None` for another block.
fn parts_effective_at(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<PartSlots> {
    parts_at(host, level, pos).map(|parts| {
        with_extra_dimensional_parts(
            host,
            level,
            pos,
            with_effect_parts(
                host,
                level,
                pos,
                with_network_parts(
                    host,
                    level,
                    pos,
                    with_audio_parts(
                        host,
                        level,
                        pos,
                        with_blockreader_parts(
                            host,
                            level,
                            pos,
                            with_entity_parts(
                                host,
                                level,
                                pos,
                                with_entity_writer_parts(
                                    host,
                                    level,
                                    pos,
                                    with_machine_parts(
                                        host,
                                        level,
                                        pos,
                                        with_machine_writer_parts(
                                            host,
                                            level,
                                            pos,
                                            with_audio_writer_parts(
                                                host,
                                                level,
                                                pos,
                                                with_inventory_writer_parts(
                                                    host, level, pos, parts,
                                                ),
                                            ),
                                        ),
                                    ),
                                ),
                            ),
                        ),
                    ),
                ),
            ),
        )
    })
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
    write_saved_flag(host, level, pos, &machine_tag(face), on)
}

/// Save (or clear) the Machine Writer flag on a cable face.
fn set_machine_writer_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> bool {
    write_saved_flag(host, level, pos, &machine_writer_tag(face), on)
}

/// Save (or clear) the Entity Reader flag on a cable face (slice 31).
fn set_entity_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> bool {
    write_saved_flag(host, level, pos, &entity_tag(face), on)
}

/// Save (or clear) the Entity Writer flag on a cable face.
fn set_entity_writer_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> bool {
    write_saved_flag(host, level, pos, &entity_writer_tag(face), on)
}

/// Save (or clear) the Block Reader flag on a cable face (slice 32).
fn set_blockreader_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> bool {
    write_saved_flag(host, level, pos, &blockreader_tag(face), on)
}

/// Save (or clear) the Audio Reader flag on a cable face.
fn set_audio_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> bool {
    write_saved_flag(host, level, pos, &audio_tag(face), on)
}

/// Save (or clear) the Audio Writer flag on a cable face.
fn set_audio_writer_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> bool {
    write_saved_flag(host, level, pos, &audio_writer_tag(face), on)
}

/// Save (or clear) the Network Reader flag on a cable face.
fn set_network_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> bool {
    write_saved_flag(host, level, pos, &network_tag(face), on)
}

/// Save (or clear) the Extra-Dimensional Reader flag on a cable face.
fn set_extra_dimensional_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> bool {
    write_saved_flag(host, level, pos, &extra_dimensional_tag(face), on)
}

/// Save (or clear) the Effect Writer flag on a cable face.
fn set_effect_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> bool {
    write_saved_flag(host, level, pos, &effect_tag(face), on)
}

/// Save (or clear) the Inventory Writer flag on a cable face.
fn set_inventory_writer_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> bool {
    write_saved_flag(host, level, pos, &inventory_writer_tag(face), on)
}

/// Save (or clear) the flag of a part that lives in the cable's block entity
/// rather than its state; false for a state part.
fn set_saved_part_flag(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    part: Part,
    face: usize,
    on: bool,
) -> bool {
    match part {
        Part::MachineReader => set_machine_flag(host, level, pos, face, on),
        Part::EntityReader => set_entity_flag(host, level, pos, face, on),
        Part::BlockReader => set_blockreader_flag(host, level, pos, face, on),
        Part::AudioReader => set_audio_flag(host, level, pos, face, on),
        Part::NetworkReader => set_network_flag(host, level, pos, face, on),
        Part::EffectWriter => set_effect_flag(host, level, pos, face, on),
        Part::InventoryWriter => set_inventory_writer_flag(host, level, pos, face, on),
        Part::MachineWriter => set_machine_writer_flag(host, level, pos, face, on),
        Part::EntityWriter => set_entity_writer_flag(host, level, pos, face, on),
        Part::AudioWriter => set_audio_writer_flag(host, level, pos, face, on),
        Part::ExtraDimensionalReader => set_extra_dimensional_flag(host, level, pos, face, on),
        _ => false,
    }
}

/// Clear every saved part flag on `face` of the cable at `pos`. A face holds
/// one part, so replacing any saved-flag part (including clearing the face to
/// `none`) must clear the whole flag set before the new flag is written.
fn clear_saved_part_flags(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, face: usize) {
    for clear in [
        set_machine_flag,
        set_machine_writer_flag,
        set_entity_flag,
        set_entity_writer_flag,
        set_blockreader_flag,
        set_audio_flag,
        set_audio_writer_flag,
        set_network_flag,
        set_extra_dimensional_flag,
        set_effect_flag,
        set_inventory_writer_flag,
    ] {
        let _ = clear(host, level, pos, face, false);
    }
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

/// One battery tick: queue it for the level tick's end, where the auto-export
/// runs (the tick itself writes nothing, as the generator's does).
pub(crate) fn on_battery_block_entity_tick(
    host: &mut dyn ServerHost,
    event: &mut BlockEntityTickEvent<'_>,
) {
    let dimension = host.dimension();
    with_state(|state| state.batteries.insert((dimension, event.pos)));
}

/// A placed Coal Generator gets a block entity for its buffer, fuel slot and
/// burn progress.
pub(crate) fn on_generator_block_entity(
    _level: LevelSide,
    event: &mut BlockEntityEvent<'_>,
) -> Option<Compound> {
    (event.block == GENERATOR).then(Compound::new)
}

/// A placed Squeezer gets a block entity for its resin tank (the pin tank's
/// `fluids` list storage).
pub(crate) fn on_squeezer_block_entity(
    _level: LevelSide,
    event: &mut BlockEntityEvent<'_>,
) -> Option<Compound> {
    (event.block == SQUEEZER).then(Compound::new)
}

/// A placed Drying Basin gets a block entity for its resin tank, drying
/// progress and output.
pub(crate) fn on_basin_block_entity(
    _level: LevelSide,
    event: &mut BlockEntityEvent<'_>,
) -> Option<Compound> {
    (event.block == BASIN).then(Compound::new)
}

/// One basin tick: queue it for the level tick's end, where the drying runs
/// (the tick itself writes nothing, as the generator's does).
pub(crate) fn on_basin_block_entity_tick(
    host: &mut dyn ServerHost,
    event: &mut BlockEntityTickEvent<'_>,
) {
    let dimension = host.dimension();
    with_state(|state| state.basins.insert((dimension, event.pos)));
}

/// Clicking a Squeezer with a menril log squeezes it into the tank
/// (upstream drops the item in from above and squeezes at full height; the
/// click is this slice's player path and `/integrateddynamics squeeze` the
/// harness one, mirroring the generator's coal click). A nonempty tank
/// refuses; the log is consumed outside creative, as a part item is.
pub(crate) fn on_squeezer_use_item_on(
    host: &mut dyn ServerHost,
    event: &mut UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    let click = event.click;
    let stack = click.stack?;
    let held = stack.item().id(host).to_owned();
    squeeze_recipe(&held)?;
    if click.dimension.key().id() != host.dimension() {
        return None;
    }
    let level = host.level(host.dimension())?;
    if !is_squeezer(host, level, click.pos) {
        return None;
    }
    match squeeze_at(host, level, click.pos, &held) {
        Ok(line) => {
            let resource = ItemResource::of(stack);
            let place = ItemPlace::PlayerHand {
                player: click.player,
                hand: click.hand,
            };
            let _ =
                host.transaction(|host, tx| Ok::<u32, ()>(place.extract(host, tx, &resource, 1)));
            tell(host, click.player, format!("Integrated Dynamics: {line}"));
            Some(InteractionResult::Success)
        }
        Err(reason) => {
            tell(host, click.player, reason);
            Some(InteractionResult::Fail)
        }
    }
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
    // Slice 37: auto-export every Energy Battery that ticked, before the
    // cables, so a facing Machine Reader's channel carries this tick's charge.
    let batteries: Vec<Pos> = with_state(|state| {
        let this_level: Vec<Pos> = state
            .batteries
            .iter()
            .filter(|(queued_dimension, _)| *queued_dimension == dimension)
            .map(|(_, pos)| *pos)
            .collect();
        for pos in &this_level {
            state.batteries.remove(&(dimension, *pos));
        }
        this_level
    });
    for pos in batteries {
        if is_battery(&*host, level, pos) {
            export_battery_energy(host, level, pos);
        }
    }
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
    // Slice 16: dry every basin that ticked, likewise before the cables.
    let basins: Vec<Pos> = with_state(|state| {
        let this_level: Vec<Pos> = state
            .basins
            .iter()
            .filter(|(queued_dimension, _)| *queued_dimension == dimension)
            .map(|(_, pos)| *pos)
            .collect();
        for pos in &this_level {
            state.basins.remove(&(dimension, *pos));
        }
        this_level
    });
    for pos in basins {
        if !is_basin(&*host, level, pos) {
            continue;
        }
        let mut basin = basin_at(&*host, level, pos);
        let before = basin;
        basin.tick_one();
        if basin != before {
            let _ = set_basin(host, level, pos, basin);
        }
    }
    // Slice 19: work every mechanical machine that ticked, likewise before
    // the cables recompute, so a facing reader sees this tick's output.
    let mechs: Vec<Pos> = with_state(|state| {
        let this_level: Vec<Pos> = state
            .mechs
            .iter()
            .filter(|(queued_dimension, _)| *queued_dimension == dimension)
            .map(|(_, pos)| *pos)
            .collect();
        for pos in &this_level {
            state.mechs.remove(&(dimension, *pos));
        }
        this_level
    });
    for pos in mechs {
        if is_mech_squeezer(&*host, level, pos) {
            let mut machine = mech_squeezer_at(&*host, level, pos);
            let before = machine;
            machine.tick_one();
            if machine != before {
                let _ = set_mech_squeezer(host, level, pos, machine);
            }
        } else if is_mech_basin(&*host, level, pos) {
            let mut basin = mech_basin_at(&*host, level, pos);
            let before = basin;
            basin.tick_one();
            if basin != before {
                let _ = set_mech_basin(host, level, pos, basin);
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
        let (network, readings, carried) = {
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
            // The network's one typed reader value: the first string, long or
            // integer aspect read (cable walk order, then face order) is carried
            // into every touching Variable Store after the reads.
            let mut carried: Option<TypedValue> = None;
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
                    let view = world_view(&*host, level, target);
                    readings.push(i32::from(world_reading(aspect, view)));
                    // A long aspect (`time`/`totaltime`) has no redstone level: its
                    // exact value is the network's carried typed value, written into
                    // the touching stores below, like a string aspect's.
                    if carried.is_none()
                        && let Some(value) =
                            world_long_reading(aspect, world_long_view(&*host, level))
                    {
                        carried = Some(TypedValue::Long(value));
                    }
                    // An integer aspect (`daytime`) is carried the same way: its
                    // exact integer reaches the stores while its clamp is the
                    // channel reading above.
                    if carried.is_none()
                        && let Some(value) = world_integer_reading(aspect, view)
                    {
                        carried = Some(TypedValue::Integer(i64::from(value)));
                    }
                }
                for face in parts.block_reader_faces() {
                    // A block reader samples the block on its own face: upstream's
                    // block aspects read the target position, its light and its
                    // non-air boolean. The exact integer feeds only the channel here
                    // (clamped 0..15); the `info` readout reports it exact.
                    let target = neighbours(pos)[face];
                    let aspect = block_aspect(&*host, level, pos, face);
                    let view = block_view(&*host, level, target);
                    readings.push(i32::from(block_redstone_level(block_reading(aspect, view))));
                    // A string aspect (dimension/biome) has no redstone level: its
                    // text is the network's carried typed value, written into the
                    // touching stores below.
                    if carried.is_none() {
                        let text = block_text_view(&*host, level, target);
                        if let Some(text) = block_text_reading(aspect, &text) {
                            carried = Some(TypedValue::String(text.to_owned()));
                        }
                    }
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
                    readings.push(i32::from(machine_redstone_level(machine_reading_at(
                        &mut *host, level, target, side, aspect,
                    ))));
                }
                // An entity reader samples the item frame in the block on its
                // own face, as upstream's PROP_GET_ITEMFRAME does. The exact
                // rotation feeds only the channel here; the `info` readout
                // reports it exact.
                for face in parts.entity_reader_faces() {
                    let aspect = entity_aspect(&*host, level, pos, face);
                    let rotation = item_frame_rotation_at(&mut *host, pos, face);
                    readings.push(i32::from(entity_redstone_level(entity_reading(
                        aspect, rotation,
                    ))));
                }
                // An audio reader reads the newest remembered play of its
                // instrument near the block on its face, as upstream's Audio
                // aspects read their instrument's recorded note events. The
                // exact note feeds only the channel here (clamped 0..15);
                // the `info` readout reports it exact.
                for face in parts.audio_reader_faces() {
                    readings.push(i32::from(audio_redstone_level(audio_note_at(
                        &*host, level, pos, face,
                    ))));
                }
                // A network reader reads the size of the network it belongs
                // to, as upstream's elementcount counts the network's
                // elements: the walk above is the connected cable set, this
                // port's only network elements. The exact count feeds only the
                // channel here (clamped 0..15); the `info` readout reports it
                // exact.
                for face in parts.network_reader_faces() {
                    let aspect = network_aspect(&*host, level, pos, face);
                    let reading = network_reading(aspect, network.len());
                    readings.push(i32::from(network_redstone_level(reading)));
                }
                // An extra-dimensional reader samples a value shared for all
                // dimensions (upstream's `getPlayerCount()` on the server):
                // the online player count, exact in `info` and clamped to the
                // one integer channel here. The double `tps` aspect has no
                // redstone level; its exact ticks per second is the network's
                // carried double typed value, written into the touching
                // stores below, like a World Reader's long/integer.
                for face in parts.extra_dimensional_reader_faces() {
                    let aspect = extra_dimensional_aspect(&*host, level, pos, face);
                    let players = (*host).players().server_players().len();
                    let reading = extra_dimensional_reading(aspect, players);
                    readings.push(i32::from(extra_dimensional_redstone_level(reading)));
                    if carried.is_none() && aspect == ExtraDimensionalAspect::Tps {
                        let (rate, mspt) = (*host).tick_stats();
                        carried = Some(TypedValue::Double(
                            extra_dimensional_tps(rate, mspt).to_bits(),
                        ));
                    }
                }
            }
            (network, readings, carried)
        };
        let value = channel_value(&readings);
        for pos in network {
            done.insert(pos);
            let Some(parts) = parts_at(host, level, pos) else {
                continue;
            };
            // A typed reader value (a Block Reader's string or a World Reader's
            // long or integer) is carried into every Variable Store touching the
            // network (the reader-to-variable bridge): the store keeps the exact
            // value while its redstone level is what the store's own clamp reads.
            // Written only when it differs, so a settled value is not re-merged
            // every tick.
            if let Some(carried) = &carried {
                for target in neighbours(pos) {
                    if is_store(&*host, level, target)
                        && typed_at(&*host, level, target).as_ref() != Some(carried)
                    {
                        let _ = set_typed_value(host, level, target, carried.clone());
                    }
                }
            }
            let changed = set_value(host, level, pos, value);
            with_state(|state| state.values.insert((dimension, pos), value));
            // An Effect Writer applies its aspect to the living entity on its
            // face with the channel's duration (channel 0 applies nothing and
            // the effect then runs out on its own).
            if let Some(effective) = parts_effective_at(&*host, level, pos) {
                for face in effective.effect_writer_faces() {
                    apply_effect_writer(host, level, pos, face, value);
                }
                // An Inventory Writer keeps the container on its face at the
                // channel's count of the carried menril chunk, through the
                // pin's ITEMS handler the Inventory Reader reads.
                for face in effective.inventory_writer_faces() {
                    apply_inventory_writer(host, level, pos, face, value);
                }
                // A Machine Writer tops the energy storage on its face up to
                // the channel's FE count, through the pin's ENERGY handler the
                // Machine Reader reads.
                for face in effective.machine_writer_faces() {
                    apply_machine_writer(host, level, pos, face, value);
                }
                // An Entity Writer turns the item frames in the block on its
                // face to the channel's rotation, through the pin's
                // set_item_frame_rotation the Entity Reader reads back.
                for face in effective.entity_writer_faces() {
                    apply_entity_writer(host, pos, face, value);
                }
                // An Audio Writer plays its aspect's note at the channel value
                // and records the play where the Audio Reader reads plays.
                for face in effective.audio_writer_faces() {
                    apply_audio_writer(host, level, pos, face, value);
                }
            }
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
    let was_basin = level.state_block(event.old) == Some(BASIN);
    let is_basin = level.state_block(event.new) == Some(BASIN);
    let was_mech = level.state_block(event.old) == Some(MECHSQUEEZER)
        || level.state_block(event.old) == Some(MECHBASIN);
    let is_mech = level.state_block(event.new) == Some(MECHSQUEEZER)
        || level.state_block(event.new) == Some(MECHBASIN);
    if (!was_cable || is_cable)
        && (!was_generator || is_generator)
        && (!was_basin || is_basin)
        && (!was_mech || is_mech)
    {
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
        if was_basin && !is_basin {
            state.basins.remove(&(dimension, pos));
        }
        if was_mech && !is_mech {
            state.mechs.remove(&(dimension, pos));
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
        state
            .basins
            .retain(|(kept, pos)| !(*kept == dimension && in_chunk(*pos, chunk)));
        state
            .mechs
            .retain(|(kept, pos)| !(*kept == dimension && in_chunk(*pos, chunk)));
    });
}

/// A level closed: drop what was kept for it (its queued ticks and its channel
/// values). The saved compounds keep the values a reload restores from.
pub(crate) fn on_level_unload(dimension: &str) {
    with_state(|state| {
        state.queued.retain(|(kept, _)| *kept != dimension);
        state.generators.retain(|(kept, _)| *kept != dimension);
        state.basins.retain(|(kept, _)| *kept != dimension);
        state.mechs.retain(|(kept, _)| *kept != dimension);
        state.plays.retain(|(kept, _)| *kept != dimension);
        state.written.retain(|(kept, _, _), _| *kept != dimension);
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
        crate::ENTITY_READER => Part::EntityReader,
        crate::BLOCK_READER => Part::BlockReader,
        crate::AUDIO_READER => Part::AudioReader,
        crate::AUDIO_WRITER => Part::AudioWriter,
        crate::NETWORK_READER => Part::NetworkReader,
        crate::EFFECT_WRITER => Part::EffectWriter,
        crate::INVENTORY_WRITER => Part::InventoryWriter,
        crate::MACHINE_WRITER => Part::MachineWriter,
        crate::ENTITY_WRITER => Part::EntityWriter,
        crate::EXTRA_DIMENSIONAL_READER => Part::ExtraDimensionalReader,
        _ => return None,
    };
    let face = face_of_normal(click.hit.face)?;
    if click.dimension.key().id() != host.dimension() {
        return None;
    }
    let level = host.level(host.dimension())?;
    if part.saved_in_block_entity() {
        // Slices 7/31/32/40/41 save these parts in the cable's block entity,
        // not a blockstate value (the state census in `notes.md`): the click
        // writes the face's saved flag instead of a property.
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
        if !set_saved_part_flag(host, level, click.pos, part, face, true) {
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
    event.commands.push(Command::new(
        "integrateddynamics slot <pos:block_pos> <face:word> <slot:word>",
    ));
    event
        .commands
        .push(Command::new("integrateddynamics probe <pos:block_pos>"));
    // The value is the rest of the line, not one word: a word argument is Brigadier's word
    // string (ASCII letters, digits, `_ - . +` only), so a list's commas or a string's spaces
    // would never reach the handler.
    event.commands.push(Command::new(
        "integrateddynamics variable <pos:block_pos> <type:word> <value:text>",
    ));
    event.commands.push(Command::new(
        "integrateddynamics battery <pos:block_pos> <amount:word>",
    ));
    event.commands.push(Command::new(
        "integrateddynamics fuel <pos:block_pos> <count:word>",
    ));
    event.commands.push(Command::new(
        "integrateddynamics squeeze <pos:block_pos> [item:word]",
    ));
    event.commands.push(Command::new(
        "integrateddynamics dry <pos:block_pos> [fluid:word]",
    ));
    event.commands.push(Command::new(
        "integrateddynamics transform <src:block_pos> <dst:block_pos> <op:word>",
    ));
    event.commands.push(Command::new(
        "integrateddynamics power <pos:block_pos> <amount:word>",
    ));
    for command in [
        "integrateddynamics mechsqueeze <pos:block_pos> [item:word]",
        "integrateddynamics mechdry <pos:block_pos> [fluid:word]",
    ] {
        event.commands.push(Command::new(command));
    }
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
    // `transform` names its positions src/dst; every other subcommand's first
    // position is `pos` (the source store for transform).
    let pos_arg = if subcommand == "transform" {
        block_pos(invocation, "src")
    } else {
        block_pos(invocation, "pos")
    };
    let Some(pos) = pos_arg else {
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
            if is_squeezer(host, level, pos) {
                let tank = squeezer_at(host, level, pos);
                reply(host, &squeezer_line(pos, tank));
                return Flow::Cancel;
            }
            if is_basin(host, level, pos) {
                let basin = basin_at(host, level, pos);
                reply(host, &basin_line(pos, basin));
                return Flow::Cancel;
            }
            if is_mech_squeezer(host, level, pos) {
                let machine = mech_squeezer_at(host, level, pos);
                reply(host, &mech_squeezer_line(pos, machine));
                return Flow::Cancel;
            }
            if is_mech_basin(host, level, pos) {
                let basin = mech_basin_at(host, level, pos);
                reply(host, &mech_basin_line(pos, basin));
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
            let entities = entities_line(&mut *host, level, pos, parts);
            if !entities.is_empty() {
                reply(
                    host,
                    &format!("Logic Cable at {x},{y},{z}: entities {entities}"),
                );
            }
            let blocks = blocks_line(host, level, pos, parts);
            if !blocks.is_empty() {
                reply(
                    host,
                    &format!("Logic Cable at {x},{y},{z}: blocks {blocks}"),
                );
            }
            let audio = audios_line(host, level, pos, parts);
            if !audio.is_empty() {
                reply(host, &format!("Logic Cable at {x},{y},{z}: audio {audio}"));
            }
            let audio_written = audio_written_line(host, level, pos, parts);
            if !audio_written.is_empty() {
                reply(
                    host,
                    &format!("Logic Cable at {x},{y},{z}: audio_written {audio_written}"),
                );
            }
            let networks = networks_line(host, level, pos, parts);
            if !networks.is_empty() {
                reply(
                    host,
                    &format!("Logic Cable at {x},{y},{z}: networks {networks}"),
                );
            }
            let effects = effects_line(&mut *host, level, pos, parts);
            if !effects.is_empty() {
                reply(
                    host,
                    &format!("Logic Cable at {x},{y},{z}: effects {effects}"),
                );
            }
            let extra_dimensional = extradimensional_line(host, level, pos, parts);
            if !extra_dimensional.is_empty() {
                reply(
                    host,
                    &format!("Logic Cable at {x},{y},{z}: extradimensional {extra_dimensional}"),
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
                    "Integrated Dynamics: unknown part (none|reader|writer|world_reader|inventory_reader|fluid_reader|machine_reader|entity_reader|block_reader|audio_reader|audio_writer|network_reader|effect_writer|inventory_writer|machine_writer|entity_writer|extradimensional_reader)",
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
            if part.saved_in_block_entity() {
                // Slices 7/31/32/40/41 save these parts in the cable's block
                // entity, not a blockstate value (see `machine_tag`/
                // `entity_tag`/`blockreader_tag`/`audio_tag`/`network_tag`):
                // clear the face's state part, then set its saved flag.
                let _ = host.set_block_property(pos, &face_property(face), Part::None.name());
                clear_saved_part_flags(host, level, pos, face);
                if set_saved_part_flag(host, level, pos, part, face, true) {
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
            // `none` clears the face even when its state property is already
            // `none` (the engine reports no change in that case).
            let set = host.set_block_property(pos, &face_property(face), part.name())
                || part == Part::None;
            if set {
                // Any other part (or none) on the face replaces every saved
                // part flag there.
                clear_saved_part_flags(host, level, pos, face);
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
            // An Entity Reader's aspect names are its own (`itemframerotation`);
            // selecting one goes through the same operator-only harness path as
            // the other readers', and an unknown name is refused by name.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::EntityReader)) {
                let Some(aspect) = word(invocation, "aspect").and_then(EntityAspect::from_name)
                else {
                    let names: Vec<&str> = EntityAspect::ALL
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
                            "Entity Reader at {x},{y},{z} ({}): aspect {}",
                            FACE_NAMES[face],
                            aspect.name()
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the aspect could not be set.");
                }
                return Flow::Cancel;
            }
            // A Block Reader's aspect names are its own (`posx`); selecting one
            // goes through the same operator-only harness path as the other
            // readers', and an unknown name is refused by name.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::BlockReader)) {
                let Some(aspect) = word(invocation, "aspect").and_then(BlockAspect::from_name)
                else {
                    let names: Vec<&str> = BlockAspect::ALL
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
                            "Block Reader at {x},{y},{z} ({}): aspect {}",
                            FACE_NAMES[face],
                            aspect.name()
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the aspect could not be set.");
                }
                return Flow::Cancel;
            }
            // An Audio Reader's aspect names are the note-block instruments
            // (`harp`, `snare`, …); selecting one goes through the same
            // operator-only harness path as the other readers', and an unknown
            // name is refused by name.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::AudioReader)) {
                let Some(aspect) = word(invocation, "aspect").and_then(AudioAspect::from_name)
                else {
                    reply(
                        host,
                        &format!(
                            "Integrated Dynamics: unknown aspect ({})",
                            AUDIO_INSTRUMENTS.join("|")
                        ),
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
                            "Audio Reader at {x},{y},{z} ({}): aspect {}",
                            FACE_NAMES[face],
                            aspect.name()
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the aspect could not be set.");
                }
                return Flow::Cancel;
            }
            // An Audio Writer's aspect names are the note-block instruments
            // plus the string `sound` aspect; the same operator-only harness
            // path, and an unknown name is refused by name.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::AudioWriter)) {
                let chosen = word(invocation, "aspect").and_then(AudioWriterAspect::from_name);
                let Some(aspect) = chosen else {
                    reply(
                        host,
                        &format!(
                            "Integrated Dynamics: unknown aspect ({}|sound)",
                            AUDIO_INSTRUMENTS.join("|")
                        ),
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
                            "Audio Writer at {x},{y},{z} ({}): aspect {}",
                            FACE_NAMES[face],
                            aspect.name()
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the aspect could not be set.");
                }
                return Flow::Cancel;
            }
            // A Network Reader's aspect names are its own (`cables`); selecting
            // one goes through the same operator-only harness path as the other
            // readers', and an unknown name is refused by name.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::NetworkReader)) {
                let Some(aspect) = word(invocation, "aspect").and_then(NetworkAspect::from_name)
                else {
                    let names: Vec<&str> = NetworkAspect::ALL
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
                            "Network Reader at {x},{y},{z} ({}): aspect {}",
                            FACE_NAMES[face],
                            aspect.name()
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the aspect could not be set.");
                }
                return Flow::Cancel;
            }
            // An Extra-Dimensional Reader's aspect names are its own
            // (`playercount`); selecting one goes through the same
            // operator-only harness path as the other readers', and an unknown
            // name is refused by name.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::ExtraDimensionalReader))
            {
                let Some(aspect) =
                    word(invocation, "aspect").and_then(ExtraDimensionalAspect::from_name)
                else {
                    let names: Vec<&str> = ExtraDimensionalAspect::ALL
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
                            "Extra-Dimensional Reader at {x},{y},{z} ({}): aspect {}",
                            FACE_NAMES[face],
                            aspect.name()
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the aspect could not be set.");
                }
                return Flow::Cancel;
            }
            // An Effect Writer's aspect names are its own (`speed`); selecting
            // one goes through the same operator-only harness path as the other
            // parts', and an unknown name is refused by name.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::EffectWriter)) {
                let Some(aspect) = word(invocation, "aspect").and_then(EffectAspect::from_name)
                else {
                    let names: Vec<&str> = EffectAspect::ALL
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
                            "Effect Writer at {x},{y},{z} ({}): aspect {}",
                            FACE_NAMES[face],
                            aspect.name()
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the aspect could not be set.");
                }
                return Flow::Cancel;
            }
            // An Inventory Writer's direction is the aspect it selects
            // (`insert` or `extract`); the same operator-only harness path,
            // and an unknown name is refused by name.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::InventoryWriter)) {
                let Some(direction) =
                    word(invocation, "aspect").and_then(InventoryDirection::from_name)
                else {
                    let names: Vec<&str> =
                        InventoryDirection::ALL.iter().map(|d| d.name()).collect();
                    reply(
                        host,
                        &format!(
                            "Integrated Dynamics: unknown direction ({})",
                            names.join("|")
                        ),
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
                if set_aspect(host, level, pos, face, direction.name()) {
                    // A new direction re-arms the one-shot extract.
                    let _ = write_saved_byte(host, level, pos, &inventory_applied_tag(face), 0);
                    reply(
                        host,
                        &format!(
                            "Inventory Writer at {x},{y},{z} ({}): direction {}",
                            FACE_NAMES[face],
                            direction.name()
                        ),
                    );
                } else {
                    reply(host, "Integrated Dynamics: the aspect could not be set.");
                }
                return Flow::Cancel;
            }
            // Upstream's machine writer registers no aspects at 1.38.2: the
            // port's one channel is the FE count it inserts, so there is
            // nothing to select - the command says so by name instead of
            // falling through to the World Reader refusal.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::MachineWriter)) {
                let [x, y, z] = pos;
                reply(
                    host,
                    &format!(
                        "Machine Writer at {x},{y},{z} ({}): no aspects (it inserts energy)",
                        FACE_NAMES[face]
                    ),
                );
                return Flow::Cancel;
            }
            // Upstream's entity writer registers no aspects at 1.38.2 either
            // (its registry list is empty): the command names the part instead
            // of falling through to the World Reader refusal.
            if face_parts.is_some_and(|parts| parts.get(face) == Some(Part::EntityWriter)) {
                let [x, y, z] = pos;
                reply(
                    host,
                    &format!(
                        "Entity Writer at {x},{y},{z} ({}): no aspects (it turns the item frame on its face)",
                        FACE_NAMES[face]
                    ),
                );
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
        "slot" => {
            // The Inventory Writer's slot selector: the pin's
            // `ResourceHandler<ItemResource>` has the indexed `insert`/
            // `extract` beside `insert_any`/`extract_any`, so either direction
            // can target one named slot. `any` clears the selector (the whole
            // handler, the default).
            let Some(face) = word(invocation, "face")
                .and_then(|name| FACE_NAMES.iter().position(|k| *k == name))
            else {
                reply(
                    host,
                    "Integrated Dynamics: unknown face (down|up|north|south|west|east)",
                );
                return Flow::Cancel;
            };
            let Some(parts) = parts_effective_at(host, level, pos) else {
                reply(host, "Integrated Dynamics: no Logic Cable there.");
                return Flow::Cancel;
            };
            if parts.get(face) != Some(Part::InventoryWriter) {
                reply(
                    host,
                    &format!(
                        "Integrated Dynamics: no Inventory Writer on the {} side",
                        FACE_NAMES[face]
                    ),
                );
                return Flow::Cancel;
            }
            let slot = match word(invocation, "slot") {
                Some("any") => None,
                Some(name) => match name.parse::<u8>() {
                    Ok(index) if index <= 127 => Some(index),
                    _ => {
                        reply(host, "Integrated Dynamics: unknown slot (any|0..127)");
                        return Flow::Cancel;
                    }
                },
                None => {
                    reply(host, "Integrated Dynamics: unknown slot (any|0..127)");
                    return Flow::Cancel;
                }
            };
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics slot needs operator permission.",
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
            let written = match slot {
                Some(index) => write_saved_byte(host, level, pos, &inventory_slot_tag(face), index),
                None => clear_saved_tag(host, level, pos, &inventory_slot_tag(face)),
            };
            if written {
                // A new selector re-arms the one-shot pull and clears the
                // last-pull readout, like a direction change.
                let _ = write_saved_byte(host, level, pos, &inventory_applied_tag(face), 0);
                let _ = write_saved_byte(host, level, pos, &inventory_extracted_tag(face), 0);
                let [x, y, z] = pos;
                let selector = slot.map_or_else(|| "any".to_string(), |index| index.to_string());
                reply(
                    host,
                    &format!(
                        "Inventory Writer at {x},{y},{z} ({}): slot {selector}",
                        FACE_NAMES[face]
                    ),
                );
            } else {
                reply(host, "Integrated Dynamics: the slot could not be set.");
            }
        }
        "variable" => {
            // The harness path for the logic programmer's value entry (a gap): it
            // writes a store at any loaded coordinates with no card cost, so it
            // requires the operator level like `part`/`aspect`. Only the types
            // this slice carries (integer, boolean, long, double, string, list)
            // parse; every other type is refused by name instead of being stored
            // lossily.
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
                    "Integrated Dynamics: unknown variable type (integer|boolean|long|double|string|list)",
                );
                return Flow::Cancel;
            };
            if type_name != "integer"
                && type_name != "boolean"
                && type_name != "long"
                && type_name != "double"
                && type_name != "string"
                && type_name != "list"
            {
                reply(
                    host,
                    &format!(
                        "Integrated Dynamics: unknown variable type {type_name} (integer|boolean|long|double|string|list)"
                    ),
                );
                return Flow::Cancel;
            }
            let Some(raw) = word(invocation, "value") else {
                reply(
                    host,
                    "Integrated Dynamics: invalid variable value (integer|boolean|long|double|string|list)",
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
            let exact = value.exact_string();
            if set_typed_value(host, level, pos, value) {
                reply(
                    host,
                    &format!("Variable Store at {x},{y},{z}: variable {exact}"),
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
        "squeeze" => {
            // The harness squeeze path for the Squeezer (upstream drops a
            // log in from above; the click with a held log is the player
            // path): squeezes one menril log into the empty tank, so the
            // stored resin reads back parsed. Operator-only like `fuel`.
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics squeeze needs operator permission.",
                );
                return Flow::Cancel;
            }
            if dimension != host.dimension() {
                reply(
                    host,
                    "Integrated Dynamics: run this command in the Squeezer's dimension.",
                );
                return Flow::Cancel;
            }
            if !is_squeezer(host, level, pos) {
                reply(host, "Integrated Dynamics: no Squeezer there.");
                return Flow::Cancel;
            }
            let item_arg = word(invocation, "item");
            let Some(item_id) = squeeze_item_arg(item_arg) else {
                reply(
                    host,
                    &format!(
                        "Integrated Dynamics: unknown squeeze item: {}",
                        item_arg.unwrap_or("")
                    ),
                );
                return Flow::Cancel;
            };
            match squeeze_at(host, level, pos, item_id) {
                Ok(line) => reply(host, &line),
                Err(reason) => reply(host, &reason),
            }
        }
        "dry" => {
            // The harness fill path for the Drying Basin (upstream fills its
            // tank by bucket or neighbour handler; neither fluid transfer
            // exists in this slice): it pours one bucket of the selected
            // fluid into the empty tank, so the stored amount reads back
            // parsed and the drying ticks run from there. Operator-only like
            // `squeeze`; the fluid defaults to menril_resin.
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics dry needs operator permission.",
                );
                return Flow::Cancel;
            }
            if dimension != host.dimension() {
                reply(
                    host,
                    "Integrated Dynamics: run this command in the Drying Basin's dimension.",
                );
                return Flow::Cancel;
            }
            if !is_basin(host, level, pos) {
                reply(host, "Integrated Dynamics: no Drying Basin there.");
                return Flow::Cancel;
            }
            let fluid_arg = word(invocation, "fluid");
            let Some(fluid) = dry_fluid_arg(fluid_arg) else {
                reply(
                    host,
                    &format!(
                        "Integrated Dynamics: unknown dry fluid: {}",
                        fluid_arg.unwrap_or("")
                    ),
                );
                return Flow::Cancel;
            };
            let mut basin = basin_at(host, level, pos);
            if !basin.fill_fluid(fluid) {
                reply(
                    host,
                    "Integrated Dynamics: this Drying Basin's tank is not empty",
                );
                return Flow::Cancel;
            }
            if set_basin(host, level, pos, basin) {
                reply(host, &basin_line(pos, basin));
            } else {
                reply(host, "Integrated Dynamics: the basin could not be filled.");
            }
        }
        "transform" => {
            // The harness transformer path (upstream applies the selected
            // operator inside a part's variable-slot chain; neither slot
            // exists here - see the slice 17 gate): reads the source
            // Variable Store's typed value, applies the operator, and
            // writes the result to the destination store. Operator-only
            // like `variable`.
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics transform needs operator permission.",
                );
                return Flow::Cancel;
            }
            if dimension != host.dimension() {
                reply(
                    host,
                    "Integrated Dynamics: run this command in the Variable Stores' dimension.",
                );
                return Flow::Cancel;
            }
            let Some(dst) = block_pos(invocation, "dst") else {
                reply(
                    host,
                    "Usage: /integrateddynamics transform <src> <dst> <operator>",
                );
                return Flow::Cancel;
            };
            if !is_store(host, level, pos) {
                reply(
                    host,
                    "Integrated Dynamics: no Variable Store at the source.",
                );
                return Flow::Cancel;
            }
            if !is_store(host, level, dst) {
                reply(
                    host,
                    "Integrated Dynamics: no Variable Store at the destination.",
                );
                return Flow::Cancel;
            }
            let Some(operator) = word(invocation, "op") else {
                reply(
                    host,
                    "Integrated Dynamics: unknown operator (increment|decrement|not)",
                );
                return Flow::Cancel;
            };
            if !matches!(operator, "increment" | "decrement" | "not") {
                reply(
                    host,
                    "Integrated Dynamics: unknown operator (increment|decrement|not)",
                );
                return Flow::Cancel;
            }
            let Some(value) = typed_at(host, level, pos) else {
                reply(
                    host,
                    "Integrated Dynamics: the source store holds no variable value",
                );
                return Flow::Cancel;
            };
            let Some(transformed) = apply_operator(operator, &value) else {
                reply(
                    host,
                    &format!(
                        "Integrated Dynamics: operator {operator} cannot be applied to {}",
                        value.exact_string()
                    ),
                );
                return Flow::Cancel;
            };
            let exact = transformed.exact_string();
            if set_typed_value(host, level, dst, transformed) {
                let [x, y, z] = dst;
                reply(
                    host,
                    &format!("Variable Store at {x},{y},{z}: variable {exact}"),
                );
            } else {
                reply(
                    host,
                    "Integrated Dynamics: the transformed value could not be stored.",
                );
            }
        }
        "power" => {
            // The harness charge path for the mechanical machines (upstream
            // fills their buffers from its energy network; the network is
            // not carried): inserts FE through the pin's ENERGY capability,
            // so the declared capacity clamps exactly as a neighbour's
            // insert would. Operator-only like `battery`.
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics power needs operator permission.",
                );
                return Flow::Cancel;
            }
            if dimension != host.dimension() {
                reply(
                    host,
                    "Integrated Dynamics: run this command in the machine's dimension.",
                );
                return Flow::Cancel;
            }
            if !is_mech_squeezer(host, level, pos) && !is_mech_basin(host, level, pos) {
                reply(host, "Integrated Dynamics: no Mechanical Machine there.");
                return Flow::Cancel;
            }
            let Some(raw) = word(invocation, "amount") else {
                reply(
                    host,
                    "Integrated Dynamics: invalid mechanical machine power",
                );
                return Flow::Cancel;
            };
            let Some(amount) = raw.parse::<u32>().ok() else {
                reply(
                    host,
                    &format!("Integrated Dynamics: invalid mechanical machine power: {raw}"),
                );
                return Flow::Cancel;
            };
            let Some(handler) = level.capability(&mut *host, &ENERGY, pos, None) else {
                reply(
                    host,
                    "Integrated Dynamics: the machine could not be charged.",
                );
                return Flow::Cancel;
            };
            let _ = host.transaction(|host, tx| Ok::<u32, ()>(handler.insert(host, tx, amount)));
            if is_mech_squeezer(host, level, pos) {
                let machine = mech_squeezer_at(host, level, pos);
                reply(host, &mech_squeezer_line(pos, machine));
            } else {
                let basin = mech_basin_at(host, level, pos);
                reply(host, &mech_basin_line(pos, basin));
            }
        }
        "mechsqueeze" => {
            // The harness input path for the Mechanical Squeezer (upstream
            // takes logs from its GUI slot or neighbours): puts one menril
            // log in the input slot so the powered ticks can work it.
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics mechsqueeze needs operator permission.",
                );
                return Flow::Cancel;
            }
            if dimension != host.dimension() {
                reply(
                    host,
                    "Integrated Dynamics: run this command in the Mechanical Squeezer's dimension.",
                );
                return Flow::Cancel;
            }
            if !is_mech_squeezer(host, level, pos) {
                reply(host, "Integrated Dynamics: no Mechanical Squeezer there.");
                return Flow::Cancel;
            }
            let mut machine = mech_squeezer_at(host, level, pos);
            let item_arg = word(invocation, "item");
            let Some(item) = squeeze_item_arg(item_arg).and_then(SqueezeInput::from_id) else {
                reply(
                    host,
                    &format!(
                        "Integrated Dynamics: unknown squeeze item: {}",
                        item_arg.unwrap_or("")
                    ),
                );
                return Flow::Cancel;
            };
            if machine.input() > 0 && machine.input_item() != item {
                reply(
                    host,
                    "Integrated Dynamics: this Mechanical Squeezer's input slot holds another item",
                );
                return Flow::Cancel;
            }
            if !machine.insert_input(item) {
                reply(
                    host,
                    "Integrated Dynamics: this Mechanical Squeezer's input slot is full",
                );
                return Flow::Cancel;
            }
            if set_mech_squeezer(host, level, pos, machine) {
                reply(host, &mech_squeezer_line(pos, machine));
            } else {
                reply(host, "Integrated Dynamics: the log could not be loaded.");
            }
        }
        "mechdry" => {
            // The harness fill path for the Mechanical Drying Basin (its
            // tank fills by bucket or neighbour handler upstream): pours
            // one bucket of resin into the empty tank. Operator-only.
            if event.source.permission().level() < 2 {
                reply(
                    host,
                    "Integrated Dynamics: /integrateddynamics mechdry needs operator permission.",
                );
                return Flow::Cancel;
            }
            if dimension != host.dimension() {
                reply(
                    host,
                    "Integrated Dynamics: run this command in the Mechanical Drying Basin's dimension.",
                );
                return Flow::Cancel;
            }
            if !is_mech_basin(host, level, pos) {
                reply(
                    host,
                    "Integrated Dynamics: no Mechanical Drying Basin there.",
                );
                return Flow::Cancel;
            }
            let mut basin = mech_basin_at(host, level, pos);
            let fluid_arg = word(invocation, "fluid");
            let Some(fluid) = dry_fluid_arg(fluid_arg) else {
                reply(
                    host,
                    &format!(
                        "Integrated Dynamics: unknown dry fluid: {}",
                        fluid_arg.unwrap_or("")
                    ),
                );
                return Flow::Cancel;
            };
            if basin.output() > 0 {
                reply(
                    host,
                    "Integrated Dynamics: this Mechanical Drying Basin's output slot is full",
                );
                return Flow::Cancel;
            }
            if !basin.fill_fluid(fluid) {
                reply(
                    host,
                    "Integrated Dynamics: this Mechanical Drying Basin's tank is not empty",
                );
                return Flow::Cancel;
            }
            if set_mech_basin(host, level, pos, basin) {
                reply(host, &mech_basin_line(pos, basin));
            } else {
                reply(host, "Integrated Dynamics: the basin could not be filled.");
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
            "Usage: /integrateddynamics info <x> <y> <z> | part <x> <y> <z> <face> <part> | aspect <x> <y> <z> <face> <aspect> | variable <x> <y> <z> <type> <value> | battery <x> <y> <z> <amount> | fuel <x> <y> <z> <count> | squeeze <x> <y> <z> [item] | dry <x> <y> <z> [fluid] | transform <src> <dst> <operator> | power <x> <y> <z> <amount> | mechsqueeze <x> <y> <z> [item] | mechdry <x> <y> <z> [fluid] | probe <x> <y> <z>",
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
    let entity = parts.entity_reader_faces().map(|face| {
        format!(
            "{}={}",
            FACE_NAMES[face],
            entity_aspect(host, level, pos, face).name()
        )
    });
    let block = parts.block_reader_faces().map(|face| {
        format!(
            "{}={}",
            FACE_NAMES[face],
            block_aspect(host, level, pos, face).name()
        )
    });
    let audio = parts.audio_reader_faces().map(|face| {
        format!(
            "{}={}",
            FACE_NAMES[face],
            audio_aspect(host, level, pos, face).name()
        )
    });
    let network = parts.network_reader_faces().map(|face| {
        format!(
            "{}={}",
            FACE_NAMES[face],
            network_aspect(host, level, pos, face).name()
        )
    });
    let effect = parts.effect_writer_faces().map(|face| {
        format!(
            "{}={}",
            FACE_NAMES[face],
            effect_aspect(host, level, pos, face).name()
        )
    });
    let extra_dimensional = parts.extra_dimensional_reader_faces().map(|face| {
        format!(
            "{}={}",
            FACE_NAMES[face],
            extra_dimensional_aspect(host, level, pos, face).name()
        )
    });
    world
        .chain(inventory)
        .chain(fluid)
        .chain(machine)
        .chain(entity)
        .chain(block)
        .chain(audio)
        .chain(network)
        .chain(effect)
        .chain(extra_dimensional)
        .collect::<Vec<_>>()
        .join(",")
}

/// The Inventory Readers' exact readings on a cable as `west=count:25` (the
/// aspect name and its exact, unclamped value — the channel value above is
/// the same reading clamped to 0..15) and the Inventory Writers' read-backs as
/// `east=inserted:3` (the count of the item an insert writer puts in its
/// container) or `east=extracted:2` (the count an extract writer last pulled
/// out); empty when the cable has neither.
fn inventories_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    parts: PartSlots,
) -> String {
    // The two groups are collected apart: both closures borrow `host` mutably,
    // and one lazy chain would hold both borrows at once.
    let mut lines: Vec<String> = parts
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
        .collect();
    lines.extend(parts.inventory_writer_faces().map(|face| {
        match inventory_writer_direction(&*host, level, pos, face) {
            InventoryDirection::Insert => {
                let target = neighbours(pos)[face];
                let side = Direction::ALL[face].opposite();
                let inserted = match inventory_writer_resource(&*host) {
                    Some(resource) => {
                        inventory_resource_count(&mut *host, level, target, side, &resource)
                    }
                    None => 0,
                };
                format!("{}=inserted:{}", FACE_NAMES[face], inserted)
            }
            InventoryDirection::Extract => {
                let extracted =
                    saved_byte(&*host, level, pos, &inventory_extracted_tag(face)).unwrap_or(0);
                format!("{}=extracted:{}", FACE_NAMES[face], extracted)
            }
        }
    }));
    lines.join(",")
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
/// reading clamped to 0..15), and the Machine Writers' read-backs as
/// `east=inserted:N` (the FE the facing storage holds); empty when the cable
/// has neither.
fn energies_line(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, parts: PartSlots) -> String {
    let mut lines: Vec<String> = parts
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
                _ => format!(
                    "{}",
                    machine_reading_at(&mut *host, level, target, side, aspect)
                ),
            };
            format!("{}={}:{}", FACE_NAMES[face], aspect.name(), value)
        })
        .collect();
    lines.extend(parts.machine_writer_faces().map(|face| {
        let target = neighbours(pos)[face];
        let side = Direction::ALL[face].opposite();
        let (stored, _) = energy_at(&mut *host, level, target, side);
        format!("{}=inserted:{}", FACE_NAMES[face], stored)
    }));
    lines.join(",")
}

/// The Entity Readers' exact readings on a cable as `east=itemframerotation:3`
/// (the aspect name and its exact rotation - the channel value above is the
/// same reading clamped to 0..15) and the Entity Writers' read-backs as
/// `east=written:3` (the rotation the frame on the face carries); empty when
/// the cable has neither.
fn entities_line(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, parts: PartSlots) -> String {
    let mut lines: Vec<String> = parts
        .entity_reader_faces()
        .map(|face| {
            let aspect = entity_aspect(&*host, level, pos, face);
            let rotation = item_frame_rotation_at(&mut *host, pos, face);
            format!(
                "{}={}:{}",
                FACE_NAMES[face],
                aspect.name(),
                entity_reading(aspect, rotation)
            )
        })
        .collect();
    lines.extend(parts.entity_writer_faces().map(|face| {
        let rotation = item_frame_rotation_at(&mut *host, pos, face);
        format!("{}=written:{}", FACE_NAMES[face], rotation)
    }));
    lines.join(",")
}

/// The Block Readers' exact readings on a cable as
/// `east=posx:201,posy:102,posz:202,light:15,block:15,dimension:minecraft:the_end,biome:minecraft:the_end`
/// (every carried aspect of the face, a string aspect as its text; the channel
/// value above is the selected aspect's reading clamped to 0..15); empty when
/// the cable has none.
fn blocks_line(host: &dyn Host, level: LevelRef, pos: Pos, parts: PartSlots) -> String {
    parts
        .block_reader_faces()
        .map(|face| {
            let target = neighbours(pos)[face];
            let view = block_view(host, level, target);
            let text = block_text_view(host, level, target);
            let aspects = BlockAspect::ALL
                .iter()
                .map(|aspect| match block_text_reading(*aspect, &text) {
                    Some(value) => format!("{}:{value}", aspect.name()),
                    None => format!("{}:{}", aspect.name(), block_reading(*aspect, view)),
                })
                .collect::<Vec<_>>()
                .join(",");
            format!("{}={}", FACE_NAMES[face], aspects)
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The Audio Readers' exact readings on a cable as `east=harp:12` (the aspect
/// name and its exact note, -1 when that instrument has not played; the channel
/// value above is the same reading clamped to 0..15); empty when the cable has
/// none.
fn audios_line(host: &dyn Host, level: LevelRef, pos: Pos, parts: PartSlots) -> String {
    parts
        .audio_reader_faces()
        .map(|face| {
            let aspect = audio_aspect(host, level, pos, face);
            format!(
                "{}={}:{}",
                FACE_NAMES[face],
                aspect.name(),
                audio_note_at(host, level, pos, face)
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The Audio Writers' read-back on a cable as `east=harp:7` (an instrument
/// aspect's name and the note it last played on that face, -1 before it
/// played) or `east=sound:minecraft:block.note_block.bell` (the string `sound`
/// aspect and the exact sound id it last played, `sound:-1` before it played);
/// empty when the cable has none. A separate prefix from the readers' `audio`
/// line, so the two never mix.
fn audio_written_line(host: &dyn Host, level: LevelRef, pos: Pos, parts: PartSlots) -> String {
    let dimension = host.dimension();
    parts
        .audio_writer_faces()
        .map(|face| {
            let aspect = audio_writer_aspect(host, level, pos, face);
            let written = with_state(|state| state.written.get(&(dimension, pos, face)).cloned());
            match written {
                Some(WrittenAudio::Instrument(name, note)) => {
                    format!("{}={}:{}", FACE_NAMES[face], name, note)
                }
                Some(WrittenAudio::Sound(sound)) => {
                    format!("{}=sound:{}", FACE_NAMES[face], sound)
                }
                None => format!("{}={}:-1", FACE_NAMES[face], aspect.name()),
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The Network Readers' exact readings on a cable as `east=cables:6` (the
/// aspect name and the connected network's cable count - the channel value
/// above is the same reading clamped to 0..15); empty when the cable has none.
fn networks_line(host: &dyn Host, level: LevelRef, pos: Pos, parts: PartSlots) -> String {
    parts
        .network_reader_faces()
        .map(|face| {
            let aspect = network_aspect(host, level, pos, face);
            let count = network_size_at(host, level, pos);
            format!(
                "{}={}:{}",
                FACE_NAMES[face],
                aspect.name(),
                network_reading(aspect, count)
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The Extra-Dimensional Readers' exact readings on a cable as
/// `east=playercount:1` or `east=tps:20` (the aspect name and its exact,
/// unclamped reading - the channel value above is the integer reading clamped
/// to 0..15 and the double `tps` has no channel level); empty when the cable
/// has none.
fn extradimensional_line(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    parts: PartSlots,
) -> String {
    let players = host.players().server_players().len();
    let (rate, mspt) = host.tick_stats();
    parts
        .extra_dimensional_reader_faces()
        .map(|face| {
            let aspect = extra_dimensional_aspect(host, level, pos, face);
            let shown = match aspect {
                ExtraDimensionalAspect::PlayerCount => {
                    extra_dimensional_reading(aspect, players).to_string()
                }
                ExtraDimensionalAspect::Tps => extra_dimensional_tps(rate, mspt).to_string(),
            };
            format!("{}={}:{}", FACE_NAMES[face], aspect.name(), shown)
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The Effect Writers' read-backs on a cable as `east=speed:180` or
/// `east=speed:absent` (the aspect name and the effect's ticks left, read from
/// the living entity on the face through `living_potion_affected` /
/// `living_effect`); empty when the cable has none.
fn effects_line(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, parts: PartSlots) -> String {
    parts
        .effect_writer_faces()
        .map(|face| {
            let aspect = effect_aspect(&*host, level, pos, face);
            let shown = effect_shown(&mut *host, level, pos, face);
            format!("{}={}:{}", FACE_NAMES[face], aspect.name(), shown)
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// What one Effect Writer face shows in `info`: the effect's ticks left when
/// the living entity on the face is affected (`living_potion_affected`), else
/// `absent`.
fn effect_shown(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, face: usize) -> String {
    let aspect = effect_aspect(&*host, level, pos, face);
    let Some(key) = host.effect_key(aspect.effect_id()) else {
        return "absent".to_owned();
    };
    let Some(living) = living_at(&*host, level, neighbours(pos)[face]) else {
        return "absent".to_owned();
    };
    if !living.potion_affected(&*host, key) {
        return "absent".to_owned();
    }
    match living.effect(&*host, key) {
        Some(active) => active.duration.to_string(),
        None => "0".to_owned(),
    }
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
    fn a_frame_compound_reads_its_rotation_only_for_the_facing_part() {
        // A frame hung on the east face of the part's cable: Facing east (5).
        let frame = |facing: i8, rotation: Option<i8>| {
            let mut entries = Compound::new();
            entries.insert("Facing".into(), Tag::Byte(facing));
            if let Some(rotation) = rotation {
                entries.insert("ItemRotation".into(), Tag::Byte(rotation));
            }
            Tag::Compound(entries)
        };
        assert_eq!(frame_rotation_from_nbt(&frame(5, Some(3)), 5), Some(3));
        // The frame faces another way: not the part's frame.
        assert_eq!(frame_rotation_from_nbt(&frame(4, Some(3)), 5), None);
        // No rotation saved: Java's default 0.
        assert_eq!(frame_rotation_from_nbt(&frame(5, None), 5), Some(0));
        // Java's `%` domain is 0..7: -1 reads 7.
        assert_eq!(frame_rotation_from_nbt(&frame(5, Some(-1)), 5), Some(7));
    }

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
