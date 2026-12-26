// Pure logic for Integrated Dynamics slice 1: the Logic Cable's six part
// slots and the redstone channel that a Redstone Reader feeds and a Redstone
// Writer emits.
//
// This module has no world access: the support module reads the cable's state
// and block entity, the reader's neighbouring signal and the connected cable
// set, and calls these rules. The face order is Horizon's `Direction` order
// (`down, up, north, south, west, east`), so `face as u32` maps straight onto
// the engine's direction.
//
// Upstream (`PartTypeRedstoneReader`, `PartTypeRedstoneWriter`,
// `AspectReadBuilders.Redstone`, `AspectWriteBuilders.Redstone`) has a reader
// read the redstone level its target block gives toward the part, a writer set
// that level on its target, and status active/inactive from the bound aspect.
// This slice carries the integer channel without the variable-card layer.

/// The six faces of a Logic Cable, in `Direction` order.
pub const FACE_COUNT: usize = 6;

/// Face names, in `Direction` order (the blockstate property names).
pub const FACE_NAMES: [&str; FACE_COUNT] = ["down", "up", "north", "south", "west", "east"];

/// A part installed on one face of a cable. Upstream's cable block entity holds
/// one part per face (`BlockEntityMultipartTicking`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Part {
    /// No part on this face.
    #[default]
    None,
    /// A Redstone Reader: samples the level reaching the cable into the channel.
    Reader,
    /// A Redstone Writer: emits the channel's level on this face.
    Writer,
    /// A World Reader: samples a world property (light, weather, the day cycle)
    /// of the block on its face into the channel.
    WorldReader,
    /// An Inventory Reader: samples the item count of the container on its
    /// face into the channel.
    InventoryReader,
    /// A Fluid Reader: samples the fluid amount of the tank on its face into
    /// the channel.
    FluidReader,
    /// A Machine Reader: samples the stored energy of the machine on its face
    /// into the channel. Slice 7 stores this part in the cable's saved
    /// compound, not a blockstate value (see the census in `notes.md`).
    MachineReader,
    /// An Entity Reader: samples an aspect of the entity in the block on its
    /// face into the channel. Slice 31 stores this part in the cable's saved
    /// compound like the Machine Reader (the same state census).
    EntityReader,
    /// A Block Reader: samples an aspect of the block on its face (its
    /// position, its light or whether it is air) into the channel. Slice 32
    /// stores this part in the cable's saved compound like the Machine and
    /// Entity Readers (the same state census).
    BlockReader,
    /// An Audio Reader: samples the last note a note block played for its
    /// instrument near the block on its face into the channel. Saved in the
    /// cable's compound like the other extra readers (the same state census).
    AudioReader,
    /// A Network Reader: samples the size of the connected cable network it
    /// belongs to into the channel. Saved in the cable's compound like the
    /// other extra readers (the same state census).
    NetworkReader,
    /// An Effect Writer: applies its selected potion effect to the living
    /// entity on its face while the channel is non-zero. Saved in the cable's
    /// compound like the other extra parts (the same state census).
    EffectWriter,
    /// An Inventory Writer: keeps the container on its face at the channel's
    /// count of the carried menril chunk. Saved in the cable's compound like
    /// the other extra parts (the same state census).
    InventoryWriter,
    /// A Machine Writer: tops the energy storage on its face up to the
    /// channel's FE count. Saved in the cable's compound like the Machine
    /// Reader (the same state census).
    MachineWriter,
    /// An Entity Writer: turns the item frames in the block on its face to
    /// the channel's rotation. Saved in the cable's compound like the Entity
    /// Reader (the same state census).
    EntityWriter,
    /// An Audio Writer: plays its aspect's note-block instrument at the
    /// channel's note and records it where the Audio Reader reads plays.
    /// Saved in the cable's compound like the Audio Reader (the same state
    /// census).
    AudioWriter,
    /// An Extra-Dimensional Reader: samples a value shared for all dimensions
    /// (the server's player count) into the channel. Saved in the cable's
    /// compound like the other extra readers (the same state census).
    ExtraDimensionalReader,
}

impl Part {
    /// The part a blockstate property value names; `None` for an unknown value.
    pub fn from_name(name: &str) -> Option<Part> {
        match name {
            "none" => Some(Part::None),
            "reader" => Some(Part::Reader),
            "writer" => Some(Part::Writer),
            "world_reader" => Some(Part::WorldReader),
            "inventory_reader" => Some(Part::InventoryReader),
            "fluid_reader" => Some(Part::FluidReader),
            "machine_reader" => Some(Part::MachineReader),
            "entity_reader" => Some(Part::EntityReader),
            "block_reader" => Some(Part::BlockReader),
            "audio_reader" => Some(Part::AudioReader),
            "network_reader" => Some(Part::NetworkReader),
            "effect_writer" => Some(Part::EffectWriter),
            "inventory_writer" => Some(Part::InventoryWriter),
            "machine_writer" => Some(Part::MachineWriter),
            "entity_writer" => Some(Part::EntityWriter),
            "audio_writer" => Some(Part::AudioWriter),
            "extradimensional_reader" => Some(Part::ExtraDimensionalReader),
            _ => None,
        }
    }

    /// The blockstate property value for this part.
    pub fn name(self) -> &'static str {
        match self {
            Part::None => "none",
            Part::Reader => "reader",
            Part::Writer => "writer",
            Part::WorldReader => "world_reader",
            Part::InventoryReader => "inventory_reader",
            Part::FluidReader => "fluid_reader",
            Part::MachineReader => "machine_reader",
            Part::EntityReader => "entity_reader",
            Part::BlockReader => "block_reader",
            Part::AudioReader => "audio_reader",
            Part::NetworkReader => "network_reader",
            Part::EffectWriter => "effect_writer",
            Part::InventoryWriter => "inventory_writer",
            Part::MachineWriter => "machine_writer",
            Part::EntityWriter => "entity_writer",
            Part::AudioWriter => "audio_writer",
            Part::ExtraDimensionalReader => "extradimensional_reader",
        }
    }

    /// Whether this part lives in the cable's saved compound rather than its
    /// blockstate: the Machine, Entity, Block, Audio, Network and
    /// Extra-Dimensional Readers, the Effect Writer, the Inventory Writer, the
    /// Machine Writer and the Entity Writer (the state census in `notes.md` - a
    /// seventh state value on six faces is over the pin's 65,536-state block
    /// limit).
    pub fn saved_in_block_entity(self) -> bool {
        matches!(
            self,
            Part::MachineReader
                | Part::EntityReader
                | Part::BlockReader
                | Part::AudioReader
                | Part::NetworkReader
                | Part::EffectWriter
                | Part::InventoryWriter
                | Part::MachineWriter
                | Part::EntityWriter
                | Part::AudioWriter
                | Part::ExtraDimensionalReader
        )
    }
}

/// The reader's / writer's status, as `PartStateWriterBase` reports it: active
/// while the part has a value to work with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Inactive,
    Active,
}

impl Status {
    /// The blockstate property value.
    pub fn name(self) -> &'static str {
        match self {
            Status::Inactive => "inactive",
            Status::Active => "active",
        }
    }
}

/// The six part slots of one cable, in [`FACE_NAMES`] order.
///
/// Named `PartSlots`, not `Parts`: the SDK has its own (`Parts`, the attached
/// parts by target id) and `horizon-mod fits` resolves a source type name against
/// the SDK's surface, so the older name reported a false "no longer builds with a
/// literal" against every other Nightly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartSlots([Part; FACE_COUNT]);

impl PartSlots {
    /// No parts on any face.
    pub fn new() -> PartSlots {
        PartSlots::default()
    }

    /// The part on `face`, or `None` for an out-of-range face.
    pub fn get(self, face: usize) -> Option<Part> {
        self.0.get(face).copied()
    }

    /// The same cable with `part` on `face` (out-of-range faces are ignored).
    pub fn with(self, face: usize, part: Part) -> PartSlots {
        let mut slots = self.0;
        if let Some(slot) = slots.get_mut(face) {
            *slot = part;
        }
        PartSlots(slots)
    }

    /// Whether any face carries a writer (the cable is then a signal source).
    pub fn has_writer(self) -> bool {
        self.0.contains(&Part::Writer)
    }

    /// Whether any face carries a part at all (as upstream's multipart container
    /// answers `hasParts`), whatever the part reads or writes.
    pub fn has_part(self) -> bool {
        self.0.iter().any(|part| *part != Part::None)
    }

    /// The faces carrying a reader, in face order.
    pub fn reader_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::Reader)
            .map(|(face, _)| face)
    }

    /// The faces carrying an inventory reader, in face order.
    pub fn inventory_reader_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::InventoryReader)
            .map(|(face, _)| face)
    }

    /// The faces carrying a fluid reader, in face order.
    pub fn fluid_reader_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::FluidReader)
            .map(|(face, _)| face)
    }

    /// The faces carrying a machine reader, in face order.
    pub fn machine_reader_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::MachineReader)
            .map(|(face, _)| face)
    }

    /// The faces carrying an entity reader, in face order.
    pub fn entity_reader_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::EntityReader)
            .map(|(face, _)| face)
    }

    /// The faces carrying a block reader, in face order.
    pub fn block_reader_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::BlockReader)
            .map(|(face, _)| face)
    }

    /// The faces carrying an audio reader, in face order.
    pub fn audio_reader_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::AudioReader)
            .map(|(face, _)| face)
    }

    /// The faces carrying a network reader, in face order.
    pub fn network_reader_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::NetworkReader)
            .map(|(face, _)| face)
    }

    /// The faces carrying an effect writer, in face order.
    pub fn effect_writer_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::EffectWriter)
            .map(|(face, _)| face)
    }

    /// The faces carrying an inventory writer, in face order.
    pub fn inventory_writer_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::InventoryWriter)
            .map(|(face, _)| face)
    }

    /// The faces carrying a machine writer, in face order.
    pub fn machine_writer_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::MachineWriter)
            .map(|(face, _)| face)
    }

    /// The faces carrying an entity writer, in face order.
    pub fn entity_writer_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::EntityWriter)
            .map(|(face, _)| face)
    }

    /// The faces carrying an audio writer, in face order.
    pub fn audio_writer_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::AudioWriter)
            .map(|(face, _)| face)
    }

    /// The faces carrying a world reader, in face order.
    pub fn world_reader_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::WorldReader)
            .map(|(face, _)| face)
    }

    /// The faces carrying an extra-dimensional reader, in face order.
    pub fn extra_dimensional_reader_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::ExtraDimensionalReader)
            .map(|(face, _)| face)
    }
}

/// A World Reader aspect: the part of upstream's `Aspects.Read.World`. Six fit
/// the network's redstone channel (a boolean as 0/15, the light level as 0..15);
/// three are typed reads whose exact value the network carries into a touching
/// Variable Store: two longs (`time`, `totaltime`) and one integer (`daytime`),
/// whose clamp is also its channel reading. The remaining five aspects that
/// carry an arbitrary integer, a double, a string or a list (`raincountdown`,
/// `ticktime`, `tps`, `name`, `players`) need value types the store does not
/// carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldAspect {
    /// `read.integer.world.lightlevel`: the target block's brightest local light.
    Light,
    /// `read.boolean.world.weather.clear`: the level is not raining.
    WeatherClear,
    /// `read.boolean.world.weather.raining`: the level is raining.
    WeatherRaining,
    /// `read.boolean.world.weather.thunder`: the level is thundering.
    WeatherThunder,
    /// `read.boolean.world.isday`: vanilla's `Level.isDay`.
    IsDay,
    /// `read.boolean.world.isnight`: the inverse of `Level.isDay`.
    IsNight,
    /// `read.long.world.time`: the level's day time (`Level.getDayTime`).
    Time,
    /// `read.long.world.totaltime`: the level's game time (`Level.getGameTime`).
    TotalTime,
    /// `read.integer.world.daytime`: the level's day time modulo the Minecraft
    /// day, `(int) (world.getDayTime() % MinecraftHelpers.MINECRAFT_DAY)`.
    DayTime,
}

impl WorldAspect {
    /// Every aspect this slice carries, in the order `info` lists them.
    pub const ALL: [WorldAspect; 9] = [
        WorldAspect::Light,
        WorldAspect::WeatherClear,
        WorldAspect::WeatherRaining,
        WorldAspect::WeatherThunder,
        WorldAspect::IsDay,
        WorldAspect::IsNight,
        WorldAspect::Time,
        WorldAspect::TotalTime,
        WorldAspect::DayTime,
    ];

    /// The aspect a saved aspect name selects; `None` for a name this slice does
    /// not carry (including `none`, a face that never had one chosen).
    pub fn from_name(name: &str) -> Option<WorldAspect> {
        match name {
            "light" => Some(WorldAspect::Light),
            "weather_clear" => Some(WorldAspect::WeatherClear),
            "weather_raining" => Some(WorldAspect::WeatherRaining),
            "weather_thunder" => Some(WorldAspect::WeatherThunder),
            "isday" => Some(WorldAspect::IsDay),
            "isnight" => Some(WorldAspect::IsNight),
            "time" => Some(WorldAspect::Time),
            "totaltime" => Some(WorldAspect::TotalTime),
            "daytime" => Some(WorldAspect::DayTime),
            _ => None,
        }
    }

    /// The saved name of this aspect (the cable's `aspect_<face>` value).
    pub fn name(self) -> &'static str {
        match self {
            WorldAspect::Light => "light",
            WorldAspect::WeatherClear => "weather_clear",
            WorldAspect::WeatherRaining => "weather_raining",
            WorldAspect::WeatherThunder => "weather_thunder",
            WorldAspect::IsDay => "isday",
            WorldAspect::IsNight => "isnight",
            WorldAspect::Time => "time",
            WorldAspect::TotalTime => "totaltime",
            WorldAspect::DayTime => "daytime",
        }
    }
}

/// What a World Reader samples from the level once per level tick: the world
/// facts its aspects read. The support module fills it from the level; the rules
/// here stay free of game access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldView {
    /// The brightest local light at the block the reader faces, 0 to 15.
    pub light: u8,
    /// Whether the level is raining (`Level.isRaining`).
    pub raining: bool,
    /// Whether the level is thundering (`Level.isThundering`).
    pub thundering: bool,
    /// Whether it is day (`Level.isDay`: no fixed time and sky darkening below 4).
    pub day: bool,
    /// The level's day time in ticks (`Level.getDayTime`), counting past the
    /// day: the `daytime` aspect reads it modulo [`MINECRAFT_DAY`].
    pub day_time: i64,
}

/// What a World Reader's long aspects sample from the level: its day time
/// (`Level.getDayTime`) and its game time (`Level.getGameTime`). The support
/// module fills it from the level; the rules here stay free of game access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldLongView {
    /// The level's day time: 0 is dawn, 6000 noon, 18000 midnight.
    pub day_time: i64,
    /// The level's game time: the ticks the level has run in total.
    pub game_time: i64,
}

/// A redstone level for a boolean reading: 15 for true, 0 for false, which is
/// upstream's boolean-to-redstone conversion when a boolean feeds a writer.
const BOOLEAN_LEVEL: u8 = 15;

/// The Minecraft day in ticks (`MinecraftHelpers.MINECRAFT_DAY`): the modulus
/// of the `daytime` aspect.
pub const MINECRAFT_DAY: i64 = 24_000;

/// The integer a World Reader's `daytime` aspect reads: upstream's
/// `(int) (world.getDayTime() % MinecraftHelpers.MINECRAFT_DAY)`, Java's
/// remainder (the dividend's sign) cast to `int`.
#[must_use]
pub fn world_daytime(day_time: i64) -> i32 {
    (day_time % MINECRAFT_DAY) as i32
}

/// The redstone level a World Reader aspect reads from `view`.
pub fn world_reading(aspect: WorldAspect, view: WorldView) -> u8 {
    fn level(on: bool) -> u8 {
        if on { BOOLEAN_LEVEL } else { 0 }
    }
    match aspect {
        WorldAspect::Light => view.light.min(15),
        WorldAspect::WeatherClear => level(!view.raining),
        WorldAspect::WeatherRaining => level(view.raining),
        WorldAspect::WeatherThunder => level(view.thundering),
        WorldAspect::IsDay => level(view.day),
        WorldAspect::IsNight => level(!view.day),
        // An integer aspect keeps its exact value (`world_integer_reading`);
        // its clamp is the channel reading, as upstream's integer writer does.
        WorldAspect::DayTime => world_daytime(view.day_time).clamp(0, 15) as u8,
        // A long aspect has no redstone level (upstream's writer value aspects
        // are boolean and integer only): its exact value is `world_long_reading`.
        WorldAspect::Time | WorldAspect::TotalTime => 0,
    }
}

/// The exact long a World Reader aspect reads from `view`: the day time for
/// `time` or the game time for `totaltime`. `None` for a channel aspect, whose
/// value is a redstone level.
#[must_use]
pub fn world_long_reading(aspect: WorldAspect, view: WorldLongView) -> Option<i64> {
    match aspect {
        WorldAspect::Time => Some(view.day_time),
        WorldAspect::TotalTime => Some(view.game_time),
        _ => None,
    }
}

/// The exact integer a World Reader integer aspect reads from `view`:
/// `daytime` is the day time modulo the Minecraft day. `None` for a channel
/// aspect, whose value is a redstone level, or a long aspect.
#[must_use]
pub fn world_integer_reading(aspect: WorldAspect, view: WorldView) -> Option<i32> {
    match aspect {
        WorldAspect::DayTime => Some(world_daytime(view.day_time)),
        _ => None,
    }
}

/// An Inventory Reader aspect: the part of upstream's `Aspects.Read.Inventory`
/// this port carries. Upstream registers ten aspects; slice 5 carried `count`
/// and slice 13 adds the remaining integer, boolean and double aspects. The
/// `itemstacks` list and the item-stack slot object need typed values and
/// stay refused by name. Every reading is a pure function of the per-slot
/// counts the pin's `ITEMS` handler answers (its length is the slot count);
/// the booleans read 15/0 like the World Reader's, and `fillratio`'s exact
/// quotient is the readout while its channel carries round(ratio × 15), as
/// slices 11–12 do (see the gate log for the edges).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryAspect {
    /// `read.integer.inventory.count`: the summed stack counts of the
    /// container on the part's face (0 for an empty or absent inventory).
    Count,
    /// `read.integer.inventory.slots`: how many slots the handler answers
    /// (0 for an absent inventory).
    Slots,
    /// `read.integer.inventory.slotsfilled`: how many slots hold anything.
    SlotsFilled,
    /// `read.boolean.inventory.full`: every slot holds something (15/0;
    /// vacuously true for an absent inventory, as upstream's null reads).
    Full,
    /// `read.boolean.inventory.empty`: no slot holds anything (15/0).
    Empty,
    /// `read.boolean.inventory.nonempty`: some slot holds something (15/0).
    NonEmpty,
    /// `read.boolean.inventory.applicable`: an inventory is present (15/0).
    Applicable,
    /// `read.double.inventory.fillratio`: filled slots as a share of all
    /// slots (the exact quotient is the readout; the channel carries its
    /// 0..15 analog clamp).
    FillRatio,
}

impl InventoryAspect {
    /// Every aspect this port carries, in the order `info` lists them.
    pub const ALL: [InventoryAspect; 8] = [
        InventoryAspect::Count,
        InventoryAspect::Slots,
        InventoryAspect::SlotsFilled,
        InventoryAspect::Full,
        InventoryAspect::Empty,
        InventoryAspect::NonEmpty,
        InventoryAspect::Applicable,
        InventoryAspect::FillRatio,
    ];

    /// The aspect a saved aspect name selects; `None` for a name this port does
    /// not carry (including `none`, a face that never had one chosen).
    pub fn from_name(name: &str) -> Option<InventoryAspect> {
        match name {
            "count" => Some(InventoryAspect::Count),
            "slots" => Some(InventoryAspect::Slots),
            "slotsfilled" => Some(InventoryAspect::SlotsFilled),
            "full" => Some(InventoryAspect::Full),
            "empty" => Some(InventoryAspect::Empty),
            "nonempty" => Some(InventoryAspect::NonEmpty),
            "applicable" => Some(InventoryAspect::Applicable),
            "fillratio" => Some(InventoryAspect::FillRatio),
            _ => None,
        }
    }

    /// The saved name of this aspect (the cable's `aspect_<face>` value).
    pub fn name(self) -> &'static str {
        match self {
            InventoryAspect::Count => "count",
            InventoryAspect::Slots => "slots",
            InventoryAspect::SlotsFilled => "slotsfilled",
            InventoryAspect::Full => "full",
            InventoryAspect::Empty => "empty",
            InventoryAspect::NonEmpty => "nonempty",
            InventoryAspect::Applicable => "applicable",
            InventoryAspect::FillRatio => "fillratio",
        }
    }
}

/// The exact item count of an inventory, as upstream's count aspect sums it:
/// every slot's stack count (an empty slot contributes 0), saturating so a
/// pathological container cannot overflow the readout.
pub fn inventory_count(slot_counts: &[u32]) -> u64 {
    slot_counts
        .iter()
        .fold(0u64, |total, count| total.saturating_add(u64::from(*count)))
}

/// The exact reading an Inventory Reader aspect takes from the per-slot stack
/// counts of the container on its face (0 for an empty slot, in slot order).
/// The booleans read 15/0 with upstream's null-inventory edges on an absent
/// handler (empty slice: full and empty true, nonempty and applicable
/// false); `fillratio`'s integer is its analog channel clamp, while
/// [`inventory_fill_ratio`] gives the exact quotient for the readout.
pub fn inventory_reading(aspect: InventoryAspect, slot_counts: &[u32]) -> u64 {
    let filled = slot_counts.iter().filter(|&&count| count > 0).count();
    match aspect {
        InventoryAspect::Count => inventory_count(slot_counts),
        InventoryAspect::Slots => slot_counts.len() as u64,
        InventoryAspect::SlotsFilled => filled as u64,
        InventoryAspect::Full => u64::from(u8::from(filled == slot_counts.len()) * 15),
        InventoryAspect::Empty => u64::from(u8::from(filled == 0) * 15),
        InventoryAspect::NonEmpty => u64::from(u8::from(filled > 0) * 15),
        InventoryAspect::Applicable => u64::from(u8::from(!slot_counts.is_empty()) * 15),
        InventoryAspect::FillRatio => (inventory_fill_ratio(slot_counts) * 15.0)
            .round()
            .clamp(0.0, 15.0) as u64,
    }
}

/// Upstream's inventory `fillratio` double (Aspects.java:470-481): filled
/// slots over all slots, 0.0 for an absent inventory. A present 0-slot
/// handler would divide 0/0 upstream (NaN); this port reads 0.0, the
/// slices 11–12 guard carried over, and an absent handler is
/// indistinguishable from one here (see the gate log).
#[must_use]
pub fn inventory_fill_ratio(slot_counts: &[u32]) -> f64 {
    let filled = slot_counts.iter().filter(|&&count| count > 0).count();
    machine_fill_ratio(filled as u32, slot_counts.len() as u32)
}

/// The redstone level an exact inventory reading gives a cable network: the
/// count clamped to 0..15, as upstream's integer-to-redstone conversion reads
/// through vanilla's signal (the exact count stays the readout).
pub fn inventory_redstone_level(count: u64) -> u8 {
    count.min(15) as u8
}

/// How many items an Inventory Writer still has to put in its container: the
/// channel's count minus what the container already holds, nothing at or above
/// it (channel 0 writes nothing - the differential's empty side). The channel
/// is the port's stand-in for the itemstack count a writer aspect carries
/// upstream, so one rule keeps the container at the value the store feeds.
#[must_use]
pub fn inventory_insert_amount(channel: u8, present: u32) -> u32 {
    u32::from(channel).saturating_sub(present)
}

/// How many items a slot-addressed Inventory Writer still has to put in its
/// container: the channel's count minus what the addressed slot already holds
/// (channel 0 writes nothing - the differential's empty side). The pin's
/// `ResourceHandler<ItemResource>` has the indexed `insert` beside
/// `insert_any`, so one named slot is a narrower target of the same shortfall
/// rule, not a different one.
#[must_use]
pub fn inventory_insert_slot_amount(channel: u8, slot_present: u32) -> u32 {
    inventory_insert_amount(channel, slot_present)
}

/// The Inventory Writer's direction: which half of the pin's `ITEMS` handler
/// the writer runs on its face. Upstream's writer binds an insert or an extract
/// aspect; this port's one integer channel selects it by name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InventoryDirection {
    /// Put the channel's shortfall into the container (the default).
    #[default]
    Insert,
    /// Take the channel's count out of the container, once per applied value.
    Extract,
}

impl InventoryDirection {
    /// Every direction, for the command's carried-name list.
    pub const ALL: [InventoryDirection; 2] =
        [InventoryDirection::Insert, InventoryDirection::Extract];

    /// The direction a saved name names; `None` for an unknown name.
    pub fn from_name(name: &str) -> Option<InventoryDirection> {
        match name {
            "insert" => Some(InventoryDirection::Insert),
            "extract" => Some(InventoryDirection::Extract),
            _ => None,
        }
    }

    /// The saved name.
    pub fn name(self) -> &'static str {
        match self {
            InventoryDirection::Insert => "insert",
            InventoryDirection::Extract => "extract",
        }
    }
}

/// How many items an Inventory Writer pulls out of its container: the
/// channel's count capped by what the container holds (channel 0 pulls
/// nothing - the differential's empty side), applied once per channel value by
/// the port.
#[must_use]
pub fn inventory_extract_amount(channel: u8, present: u32) -> u32 {
    u32::from(channel).min(present)
}

/// How many items a slot-addressed Inventory Writer pulls out of its
/// container: the channel's count capped by what the addressed slot holds
/// (channel 0 pulls nothing), the same cap as the whole-handler pull. The
/// pin's `ResourceHandler<ItemResource>` has the indexed `extract` beside
/// `extract_any`, so one named slot is a narrower target, not a different rule.
#[must_use]
pub fn inventory_extract_slot_amount(channel: u8, slot_present: u32) -> u32 {
    inventory_extract_amount(channel, slot_present)
}

/// How many FE a Machine Writer still has to put in the storage on its face:
/// the channel's FE count minus what the storage already holds, nothing at or
/// above it (channel 0 writes nothing - the differential's empty side). The
/// channel is the port's stand-in for the integer aspect value a writer carries
/// upstream, so one rule keeps the storage at the value the store feeds.
#[must_use]
pub fn energy_insert_amount(channel: u8, present: u32) -> u32 {
    u32::from(channel).saturating_sub(present)
}

/// The slot an Inventory Writer's saved selector addresses: absent means the
/// whole handler (`insert_any`/`extract_any`, the slice 44 rule), a saved index
/// means exactly that slot of the pin's handler (its indexed `insert`/
/// `extract`).
#[must_use]
pub fn inventory_slot(saved: Option<u8>) -> Option<usize> {
    saved.map(usize::from)
}

/// The saved readout of a pull: the pulled count as the byte the block entity
/// stores, saturating at the byte's range (the channel is 0..15, so the
/// saturation is a guard, not a reachable value).
#[must_use]
pub fn inventory_extract_readout(pulled: u32) -> u8 {
    u8::try_from(pulled).unwrap_or(u8::MAX)
}

/// A Fluid Reader aspect: the part of upstream's `Aspects.Read.Fluid` this
/// port carries. Upstream registers fourteen aspects; slice 6 carried
/// `amount` (the activatable tank at upstream's default tank id 0) and slice
/// 12 adds the remaining integer, boolean and double aspects. The list and
/// fluid-stack/block object aspects need typed values and stay refused by
/// name. Every reading here is a pure function of the per-tank
/// (amount, capacity) pairs the pin's fluid handler answers per side; the
/// booleans read 15/0 like the World Reader's, and `fillratio`'s exact
/// quotient is the readout while its channel carries round(ratio × 15), as
/// slice 11's machine fillratio does (see the gate log for the pin's
/// resource-relative capacity read and its empty-tank scope).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidAspect {
    /// `read.integer.fluid.amount`: the amount in tank 0 of the tank on the
    /// part's face (0 for an empty or absent tank).
    Amount,
    /// `read.integer.fluid.totalamount`: the sum of every tank's amount,
    /// saturating at `i32::MAX` like upstream's int sum.
    TotalAmount,
    /// `read.integer.fluid.capacity`: tank 0's capacity for the fluid it
    /// holds (0 for an empty or absent tank; see the gate scope).
    Capacity,
    /// `read.integer.fluid.totalcapacity`: the sum of every tank's capacity,
    /// saturating at `i32::MAX`.
    TotalCapacity,
    /// `read.integer.fluid.tanks`: how many tanks the handler answers.
    Tanks,
    /// `read.boolean.fluid.full`: every tank at its capacity (15/0).
    Full,
    /// `read.boolean.fluid.empty`: no tank holds fluid (15/0).
    Empty,
    /// `read.boolean.fluid.nonempty`: some tank holds fluid (15/0).
    NonEmpty,
    /// `read.boolean.fluid.applicable`: a tank is present (15/0).
    Applicable,
    /// `read.double.fluid.fillratio`: tank 0's amount as a share of its
    /// capacity (the exact quotient is the readout; the channel carries its
    /// 0..15 analog clamp).
    FillRatio,
}

impl FluidAspect {
    /// Every aspect this port carries, in the order `info` lists them.
    pub const ALL: [FluidAspect; 10] = [
        FluidAspect::Amount,
        FluidAspect::TotalAmount,
        FluidAspect::Capacity,
        FluidAspect::TotalCapacity,
        FluidAspect::Tanks,
        FluidAspect::Full,
        FluidAspect::Empty,
        FluidAspect::NonEmpty,
        FluidAspect::Applicable,
        FluidAspect::FillRatio,
    ];

    /// The aspect a saved aspect name selects; `None` for a name this port does
    /// not carry (including `none`, a face that never had one chosen).
    pub fn from_name(name: &str) -> Option<FluidAspect> {
        match name {
            "amount" => Some(FluidAspect::Amount),
            "totalamount" => Some(FluidAspect::TotalAmount),
            "capacity" => Some(FluidAspect::Capacity),
            "totalcapacity" => Some(FluidAspect::TotalCapacity),
            "tanks" => Some(FluidAspect::Tanks),
            "full" => Some(FluidAspect::Full),
            "empty" => Some(FluidAspect::Empty),
            "nonempty" => Some(FluidAspect::NonEmpty),
            "applicable" => Some(FluidAspect::Applicable),
            "fillratio" => Some(FluidAspect::FillRatio),
            _ => None,
        }
    }

    /// The saved name of this aspect (the cable's `aspect_<face>` value).
    pub fn name(self) -> &'static str {
        match self {
            FluidAspect::Amount => "amount",
            FluidAspect::TotalAmount => "totalamount",
            FluidAspect::Capacity => "capacity",
            FluidAspect::TotalCapacity => "totalcapacity",
            FluidAspect::Tanks => "tanks",
            FluidAspect::Full => "full",
            FluidAspect::Empty => "empty",
            FluidAspect::NonEmpty => "nonempty",
            FluidAspect::Applicable => "applicable",
            FluidAspect::FillRatio => "fillratio",
        }
    }
}

/// The exact reading a Fluid Reader aspect takes from the per-tank
/// (amount, capacity) pairs of the handler on its face (in tank order,
/// upstream's default tank id 0 first). Totals saturate at `i32::MAX` like
/// upstream's int sums; the booleans read 15/0 (full needs every tank at a
/// positive capacity, so an empty or absent tank never reads full here);
/// `fillratio`'s integer is its analog channel clamp, while
/// [`fluid_fill_ratio`] gives the exact quotient for the readout.
pub fn fluid_reading(aspect: FluidAspect, tanks: &[(u32, u32)]) -> u64 {
    let tank0 = tanks.first().copied().unwrap_or((0, 0));
    let total = |amounts: bool| -> u64 {
        tanks
            .iter()
            .fold(0u64, |sum, &(amount, capacity)| {
                let part = if amounts { amount } else { capacity };
                sum.saturating_add(u64::from(part).min(u64::from(i32::MAX as u32)))
            })
            .min(u64::from(i32::MAX as u32))
    };
    match aspect {
        FluidAspect::Amount => u64::from(tank0.0),
        FluidAspect::TotalAmount => total(true),
        FluidAspect::Capacity => u64::from(tank0.1),
        FluidAspect::TotalCapacity => total(false),
        FluidAspect::Tanks => tanks.len() as u64,
        FluidAspect::Full => u64::from(
            u8::from(
                !tanks.is_empty()
                    && tanks
                        .iter()
                        .all(|&(amount, capacity)| capacity > 0 && amount >= capacity),
            ) * 15,
        ),
        FluidAspect::Empty => {
            u64::from(u8::from(tanks.iter().all(|&(amount, _)| amount == 0)) * 15)
        }
        FluidAspect::NonEmpty => {
            u64::from(u8::from(tanks.iter().any(|&(amount, _)| amount > 0)) * 15)
        }
        FluidAspect::Applicable => u64::from(u8::from(!tanks.is_empty()) * 15),
        FluidAspect::FillRatio => (fluid_fill_ratio(tank0.0, tank0.1) * 15.0)
            .round()
            .clamp(0.0, 15.0) as u64,
    }
}

/// Upstream's fluid `fillratio` double (Aspects.java:363-370): the
/// activatable tank's amount over its capacity. Upstream has no capacity-0
/// guard (0/0 reads NaN there); this port reads 0.0, the slice 11 machine
/// guard carried over (see the gate log).
#[must_use]
pub fn fluid_fill_ratio(amount: u32, capacity: u32) -> f64 {
    machine_fill_ratio(amount, capacity)
}

/// The redstone level an exact fluid reading gives a cable network: the
/// amount clamped to 0..15, as upstream's integer-to-redstone conversion reads
/// through vanilla's signal (the exact amount stays the readout).
pub fn fluid_redstone_level(amount: u64) -> u8 {
    amount.min(15) as u8
}

/// A Machine Reader aspect: the part of upstream's `Aspects.Read.Machine` energy
/// family this slice carries. Upstream registers the energy aspects on the
/// Machine Reader part (`PartTypeMachineReader`): `amount` and `capacity`
/// integers, a `fillratio` double, and eight booleans (`isenergy`, `isreceiver`,
/// `isprovider`, `canextract`, `caninsert`, `isfull`, `isempty`, `isnonempty`).
/// This port carries `amount` (slice 7), `capacity` (slice 9), the three
/// amount/capacity booleans `isfull`/`isempty`/`isnonempty` (slice 10) and
/// `fillratio` (slice 11) - the target storage's stored energy and its
/// maximum, 0 when no storage answers on the part's side. The
/// can-receive/can-extract/applicability booleans stay refused by name (the
/// pin handler has no such query).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MachineAspect {
    /// `read.integer.fe.amount`: the stored energy of the storage on the
    /// part's face (0 for an absent storage).
    Amount,
    /// `read.integer.fe.capacity`: the storage's maximum energy on the part's
    /// face (0 for an absent storage), independent of the stored amount.
    Capacity,
    /// `read.boolean.fe.isfull`: the storage is at its maximum (15/0).
    IsFull,
    /// `read.boolean.fe.isempty`: the storage holds nothing (15/0).
    IsEmpty,
    /// `read.boolean.fe.isnonempty`: the storage holds something (15/0).
    IsNonEmpty,
    /// `read.double.fe.fillratio`: stored energy as a share of the maximum
    /// (the exact quotient is the readout; the channel carries its 0..15
    /// analog clamp).
    FillRatio,
    /// `read.boolean.fe.applicable`: a storage answers on the part's face
    /// (15/0; upstream's `isenergy`).
    Applicable,
    /// `read.boolean.fe.caninsert`: a simulated 1-FE insert succeeds (15/0).
    CanInsert,
    /// `read.boolean.fe.canextract`: a simulated 1-FE extract succeeds (15/0).
    CanExtract,
}

impl MachineAspect {
    /// Every aspect this slice carries, in the order `info` lists them.
    pub const ALL: [MachineAspect; 9] = [
        MachineAspect::Amount,
        MachineAspect::Capacity,
        MachineAspect::IsFull,
        MachineAspect::IsEmpty,
        MachineAspect::IsNonEmpty,
        MachineAspect::FillRatio,
        MachineAspect::Applicable,
        MachineAspect::CanInsert,
        MachineAspect::CanExtract,
    ];

    /// The aspect a saved aspect name selects; `None` for a name this slice does
    /// not carry (including `none`, a face that never had one chosen).
    pub fn from_name(name: &str) -> Option<MachineAspect> {
        match name {
            "amount" => Some(MachineAspect::Amount),
            "capacity" => Some(MachineAspect::Capacity),
            "isfull" => Some(MachineAspect::IsFull),
            "isempty" => Some(MachineAspect::IsEmpty),
            "isnonempty" => Some(MachineAspect::IsNonEmpty),
            "fillratio" => Some(MachineAspect::FillRatio),
            "applicable" => Some(MachineAspect::Applicable),
            "caninsert" => Some(MachineAspect::CanInsert),
            "canextract" => Some(MachineAspect::CanExtract),
            _ => None,
        }
    }

    /// The saved name of this aspect (the cable's `aspect_<face>` value).
    pub fn name(self) -> &'static str {
        match self {
            MachineAspect::Amount => "amount",
            MachineAspect::Capacity => "capacity",
            MachineAspect::IsFull => "isfull",
            MachineAspect::IsEmpty => "isempty",
            MachineAspect::IsNonEmpty => "isnonempty",
            MachineAspect::FillRatio => "fillratio",
            MachineAspect::Applicable => "applicable",
            MachineAspect::CanInsert => "caninsert",
            MachineAspect::CanExtract => "canextract",
        }
    }
}

/// The exact reading a Machine Reader aspect takes from the storage on its
/// face: upstream's stored energy (`IEnergyStorage.getEnergyStored()`) for
/// `amount`, its maximum (`getMaxEnergyStored()`) for `capacity`, and for the
/// booleans upstream's 15/0 redstone form of `isfull` (stored == maximum),
/// `isempty` (stored == 0) and `isnonempty` (stored != 0). The booleans carry
/// a `capacity > 0` guard so an absent storage's (0, 0) answer reads false on
/// all three, as upstream's null storage does; every buffer this package
/// declares has capacity > 0, so present-buffer readings match upstream
/// exactly (see the gate log for the present 0-capacity edge).
/// Upstream's `fillratio` double (Aspects.java:648-657): the stored energy as
/// a share of the maximum, 0.0 for an absent storage and 0.0 when the maximum
/// is 0. The absent storage answers (0, 0) here, so both edges read 0.0
/// exactly as upstream's null storage and capacity-0 guard do.
#[must_use]
pub fn machine_fill_ratio(stored: u32, capacity: u32) -> f64 {
    if capacity == 0 {
        0.0
    } else {
        f64::from(stored) / f64::from(capacity)
    }
}

pub fn machine_reading(aspect: MachineAspect, stored: u32, capacity: u32) -> u64 {
    match aspect {
        MachineAspect::Amount => u64::from(stored),
        MachineAspect::Capacity => u64::from(capacity),
        MachineAspect::IsFull => u64::from(u8::from(capacity > 0 && stored == capacity) * 15),
        MachineAspect::IsEmpty => u64::from(u8::from(capacity > 0 && stored == 0) * 15),
        MachineAspect::IsNonEmpty => u64::from(u8::from(stored != 0) * 15),
        // The double's exact quotient is the readout (see `machine_fill_ratio`);
        // the integer a network sees is its analog clamp, round(ratio * 15),
        // saturated so an over-full answer can never exceed the channel.
        MachineAspect::FillRatio => (machine_fill_ratio(stored, capacity) * 15.0)
            .round()
            .clamp(0.0, 15.0) as u64,
        // The role booleans are not functions of (stored, capacity): the glue
        // routes them through `energy_role_reading` with handler probes.
        MachineAspect::Applicable | MachineAspect::CanInsert | MachineAspect::CanExtract => 0,
    }
}

/// The exact reading of a role boolean aspect from the handler answers the
/// glue probes: a storage's presence and whether a simulated 1-FE
/// insert/extract succeeds (upstream's `applicable`/`caninsert`/
/// `canextract`, Aspects.java:606-625). Non-role aspects answer 0 here and
/// are never routed through this function.
pub fn energy_role_reading(
    aspect: MachineAspect,
    present: bool,
    can_insert: bool,
    can_extract: bool,
) -> u64 {
    let on = match aspect {
        MachineAspect::Applicable => present,
        MachineAspect::CanInsert => present && can_insert,
        MachineAspect::CanExtract => present && can_extract,
        _ => false,
    };
    u64::from(u8::from(on) * 15)
}

/// The redstone level an exact energy reading gives a cable network: the
/// amount clamped to 0..15, as upstream's integer-to-redstone conversion reads
/// through vanilla's signal (the exact amount stays the readout).
pub fn machine_redstone_level(amount: u64) -> u8 {
    amount.min(15) as u8
}

/// An Entity Reader aspect: the part of upstream's `Aspects.Read.Entity` whose
/// value fits the network's redstone channel. Upstream registers five aspects on
/// `PartTypeEntityReader` (`PartTypeEntityReader.java:19-30`): `itemframerotation`
/// (integer), `entities` and `players` (lists), `entity` (object) and
/// `itemframecontents` (itemstack). Only the integer can ride the one-integer
/// channel; the others need the variable system's typed values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityAspect {
    /// `read.integer.entity.itemframerotation`: the item frame's rotation
    /// (0..7, 0 for no frame), `Aspects.java:214-217`.
    ItemFrameRotation,
}

impl EntityAspect {
    /// Every aspect this slice carries, in the order `info` lists them.
    pub const ALL: [EntityAspect; 1] = [EntityAspect::ItemFrameRotation];

    /// The aspect a saved aspect name selects; `None` for a name this slice does
    /// not carry (including `none`, a face that never had one chosen).
    pub fn from_name(name: &str) -> Option<EntityAspect> {
        match name {
            "itemframerotation" => Some(EntityAspect::ItemFrameRotation),
            _ => None,
        }
    }

    /// The saved name of this aspect (the cable's `aspect_<face>` value).
    pub fn name(self) -> &'static str {
        match self {
            EntityAspect::ItemFrameRotation => "itemframerotation",
        }
    }
}

/// The exact reading an Entity Reader aspect takes from the entity in the block
/// on its face: upstream's `PROP_GET_ITEMFRAME` reads `itemFrame.getRotation()`
/// (0..7) and 0 for no frame (`Aspects.java:214-217`).
#[must_use]
pub fn entity_reading(aspect: EntityAspect, rotation: u8) -> u64 {
    match aspect {
        EntityAspect::ItemFrameRotation => u64::from(rotation),
    }
}

/// The redstone level an exact entity reading gives a cable network: the value
/// clamped to 0..15 (a frame's rotation is 0..7, so the clamp never bites in
/// practice; it is the channel's standing rule).
pub fn entity_redstone_level(amount: u64) -> u8 {
    amount.min(15) as u8
}

/// The rotation an Entity Writer gives the item frames on its face from the
/// cable's channel: the integer wrapped to the frame's eight positions, as
/// vanilla's `ItemFrame.setRotation` does (`rotation % 8`, the pin's documented
/// domain). Upstream's `PartTypeEntityWriter` registers no aspects at 1.38.2
/// (an empty list), so this is the port's symmetric write half of
/// [`entity_reading`]: channel 3 is rotation 3, channel 8 is a full turn (0).
#[must_use]
pub fn entity_written_rotation(channel: u8) -> u8 {
    channel % 8
}

/// The instruments a note block plays, in the `instrument` property's order:
/// 26.3's `NoteBlockInstrument` (`horizon-world` `INSTRUMENTS`, 27 values -
/// the 23 the jar's version has plus four copper trumpet variants).
pub const AUDIO_INSTRUMENTS: [&str; 27] = [
    "harp",
    "basedrum",
    "snare",
    "hat",
    "bass",
    "flute",
    "bell",
    "guitar",
    "chime",
    "xylophone",
    "iron_xylophone",
    "cow_bell",
    "didgeridoo",
    "bit",
    "banjo",
    "pling",
    "trumpet",
    "trumpet_exposed",
    "trumpet_oxidized",
    "trumpet_weathered",
    "zombie",
    "skeleton",
    "creeper",
    "dragon",
    "wither_skeleton",
    "piglin",
    "custom_head",
];

/// An Audio Reader aspect: one per note-block instrument, as upstream's
/// `Aspects.Read.Audio` registers `forInstrument(...)` for every instrument.
/// It is an index into [`AUDIO_INSTRUMENTS`] rather than 27 enum variants: the
/// instrument list is the target game's, so a new instrument is one name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioAspect(u8);

impl AudioAspect {
    /// The aspect a part placed without a chosen one reads (the part screen is
    /// a gap): the first instrument, `harp`.
    pub const DEFAULT: AudioAspect = AudioAspect(0);

    /// The aspect of instrument `index`, or `None` past the list.
    pub fn from_index(index: u8) -> Option<AudioAspect> {
        (usize::from(index) < AUDIO_INSTRUMENTS.len()).then_some(AudioAspect(index))
    }

    /// The aspect a saved aspect name selects; `None` for a name this slice
    /// does not carry (including `none`, a face that never had one chosen).
    pub fn from_name(name: &str) -> Option<AudioAspect> {
        AUDIO_INSTRUMENTS
            .iter()
            .position(|known| *known == name)
            .and_then(|index| AudioAspect::from_index(index as u8))
    }

    /// The saved name of this aspect (the cable's `aspect_<face>` value).
    pub fn name(self) -> &'static str {
        AUDIO_INSTRUMENTS[usize::from(self.0)]
    }

    /// The instrument's index in [`AUDIO_INSTRUMENTS`].
    pub fn index(self) -> u8 {
        self.0
    }
}

/// The Audio Writer's aspects: upstream's integer instrument aspects (the
/// channel note) and its string `sound` aspect (STRING_SOUND), whose exact
/// sound id comes from the touching Variable Store's string (the per-part
/// typed channel minimum).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioWriterAspect {
    /// An instrument aspect: the channel note played on that note-block
    /// instrument (`write.integer.audio.instrument.<name>`).
    Instrument(AudioAspect),
    /// Upstream's `write.string.audio.sound` (STRING_SOUND): play the exact
    /// sound id a touching Variable Store carries.
    Sound,
}

impl AudioWriterAspect {
    /// The aspect a writer placed without one writes: the first instrument,
    /// `harp` (the part screen is a gap).
    pub const DEFAULT: AudioWriterAspect = AudioWriterAspect::Instrument(AudioAspect::DEFAULT);

    /// The writer aspect a saved aspect name selects; `None` for a name this
    /// slice does not carry. The reader's [`AudioAspect`] never accepts
    /// `sound`: the string aspect is the writer's.
    pub fn from_name(name: &str) -> Option<AudioWriterAspect> {
        if name == "sound" {
            return Some(AudioWriterAspect::Sound);
        }
        AudioAspect::from_name(name).map(AudioWriterAspect::Instrument)
    }

    /// The saved name of this writer aspect (the cable's `aspect_<face>`).
    pub fn name(self) -> &'static str {
        match self {
            AudioWriterAspect::Instrument(instrument) => instrument.name(),
            AudioWriterAspect::Sound => "sound",
        }
    }
}

/// The string input a `sound`-aspect Audio Writer reads from a touching
/// Variable Store: only a non-empty exact string value carries a sound id;
/// any other type (or the empty string) writes nothing.
#[must_use]
pub fn audio_sound_from_input(value: &TypedValue) -> Option<&str> {
    match value {
        TypedValue::String(text) if !text.is_empty() => Some(text),
        _ => None,
    }
}

/// The note pitch a `sound` aspect's played sound sits at: the sample's own
/// pitch (1.0), which is note 12 in the note block's `2^((note-12)/12)` scale.
pub const AUDIO_SOUND_NOTE: i32 = 12;

/// The remembered play a `sound`-aspect Audio Writer records when it plays
/// `sound`: a note-block sound id maps to its instrument at pitch 1.0 (note
/// 12), so the Audio Reader's instrument aspect reads it back; any other sound
/// plays audibly but names no note-block instrument.
#[must_use]
pub fn audio_written_sound(sound: &str, pos: Pos) -> Option<NotePlay> {
    let rest = sound.strip_prefix("minecraft:block.note_block.")?;
    let name = match rest.strip_prefix("imitate.") {
        Some("ender_dragon") => "dragon",
        Some(mob) => mob,
        None => rest,
    };
    let instrument = AudioAspect::from_name(name)?;
    Some(NotePlay {
        instrument: instrument.index(),
        pos,
        note: AUDIO_SOUND_NOTE,
    })
}

/// One note a note block played, as the Audio Reader remembers it: the
/// instrument (an [`AUDIO_INSTRUMENTS`] index), where it played and which note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotePlay {
    /// The played instrument's index in [`AUDIO_INSTRUMENTS`].
    pub instrument: u8,
    /// The note block's position.
    pub pos: Pos,
    /// The played note, 0..24.
    pub note: i32,
}

/// Upstream's default aspect range property (`AspectReadBuilders.Audio`
/// `PROPERTY_RANGE`), in blocks: a play farther than this from the reader's
/// target block is not read.
pub const AUDIO_RANGE: i32 = 64;

/// The note the newest remembered play of `aspect`'s instrument within
/// [`AUDIO_RANGE`] blocks of `target` carried, or upstream's `-1` when none did:
/// `AspectReadBuilders.Audio.forInstrument` walks its instrument's recorded play
/// events, keeps the ones in the same dimension type inside the range and
/// returns the first one's vanilla note id, or -1. `plays` is newest first
/// (the support module appends each play to the end and reads it back to front).
#[must_use]
pub fn audio_reading(aspect: AudioAspect, plays: &[NotePlay], target: Pos) -> i32 {
    plays
        .iter()
        .find(|play| play.instrument == aspect.index() && within_range(play.pos, target))
        .map_or(-1, |play| play.note)
}

/// Whether `pos` is inside upstream's default aspect range of `target`.
fn within_range(pos: Pos, target: Pos) -> bool {
    squared_distance(pos, target) <= i64::from(AUDIO_RANGE) * i64::from(AUDIO_RANGE)
}

/// The squared block distance between two positions (upstream's `pos.distSqr`).
fn squared_distance(a: Pos, b: Pos) -> i64 {
    let dx = i64::from(a[0]) - i64::from(b[0]);
    let dy = i64::from(a[1]) - i64::from(b[1]);
    let dz = i64::from(a[2]) - i64::from(b[2]);
    dx * dx + dy * dy + dz * dz
}

/// The redstone level an exact Audio reading gives a cable network: upstream's
/// integer through the writer's 0..15 clamp - no play (-1) and note 0 both read
/// 0, a note above 15 clamps.
#[must_use]
pub fn audio_redstone_level(note: i32) -> u8 {
    note.clamp(0, 15) as u8
}

/// The highest note a note block has (`NoteBlock`'s `note` property, 0..24).
pub const AUDIO_MAX_NOTE: i32 = 24;

/// The note an Audio Writer writes, or `None` when it writes nothing:
/// upstream's `PROP_SET` posts and plays only a note in 0..=24.
#[must_use]
pub fn audio_writable(note: i32) -> Option<i32> {
    (0..=AUDIO_MAX_NOTE).contains(&note).then_some(note)
}

/// The pitch an Audio Writer plays a note at: upstream's
/// `2^((note - 12) / 12)`, so note 12 is the sample's own pitch.
#[must_use]
pub fn audio_pitch(note: i32) -> f32 {
    2f32.powf((note as f32 - 12.0) / 12.0)
}

/// The sound an Audio Writer plays for `instrument`, mirroring the note
/// block's own `triggerEvent` mapping (the sound the reader hears as a play):
/// the instrument's note-block sound, the imitate sound for a mob head, and
/// `None` for `custom_head`, whose sound comes from the skull above the note
/// block and there is no skull here.
#[must_use]
pub fn audio_note_sound(instrument: AudioAspect) -> Option<String> {
    let name = instrument.name();
    if name == "custom_head" {
        return None;
    }
    if name == "dragon" {
        return Some("minecraft:block.note_block.imitate.ender_dragon".to_owned());
    }
    // Mob heads (and a custom head, handled above) work above the note block.
    if instrument.index() >= 20 {
        return Some(format!("minecraft:block.note_block.imitate.{name}"));
    }
    Some(format!("minecraft:block.note_block.{name}"))
}

/// The play an Audio Writer records where the Audio Reader reads plays when it
/// writes `note` at `pos`: upstream constructs a `NoteBlockEvent.Play` for its
/// instrument and note and posts it, and its own receiver records it. `None`
/// outside the note range.
#[must_use]
pub fn audio_written_play(instrument: AudioAspect, pos: Pos, note: i32) -> Option<NotePlay> {
    audio_writable(note).map(|note| NotePlay {
        instrument: instrument.index(),
        pos,
        note,
    })
}

/// A Network Reader aspect: the part of upstream's `Aspects.Read.Network` this
/// port's cable network can answer. Upstream registers `elementcount` (the
/// network's element count), `applicable`, three energy aspects, `value` and
/// `variablebyid`; this network has no energy storage and no variable system,
/// and a cable is its only element, so the element count is the one exact read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetworkAspect {
    /// `read.integer.network.elementcount`: the network's element count, which
    /// in this port is the connected cable count.
    Cables,
}

impl NetworkAspect {
    /// Every aspect this slice carries.
    pub const ALL: [NetworkAspect; 1] = [NetworkAspect::Cables];

    /// The aspect a saved name selects. Upstream's own name for the element
    /// count (`elementcount`) selects the same read as the port's `cables`;
    /// `None` for any other name (including `none`).
    pub fn from_name(name: &str) -> Option<NetworkAspect> {
        match name {
            "cables" | "elementcount" => Some(NetworkAspect::Cables),
            _ => None,
        }
    }

    /// The saved name of this aspect (the cable's `aspect_<face>` value).
    pub fn name(self) -> &'static str {
        match self {
            NetworkAspect::Cables => "cables",
        }
    }
}

/// The exact Network Reader reading: the connected network's element count,
/// which in this port is its cable count (`collect_network`'s walk length).
#[must_use]
pub fn network_reading(aspect: NetworkAspect, cables: usize) -> u64 {
    match aspect {
        NetworkAspect::Cables => cables as u64,
    }
}

/// The redstone level an exact Network reading gives a cable network: the
/// integer through the writer's 0..15 clamp.
#[must_use]
pub fn network_redstone_level(reading: u64) -> u8 {
    reading.min(15) as u8
}

/// An Extra-Dimensional Reader aspect: the part of upstream's
/// `Aspects.Read.ExtraDimensional` this port carries. The integer `playercount`
/// reads the server's online player count through the 0..15 channel and exact
/// `info` readout; the double `tps` reads the server's ticks per second
/// (`ConfigServerHost::tick_stats`) into the touching Variable Store's double
/// typed value and exact `info` readout. The integer `random`/`ticktime` and
/// list `players` aspects stay unported: the port has no server RNG read or
/// typed per-player list source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtraDimensionalAspect {
    /// `read.integer.extradimensional.playercount`: the server's player count.
    PlayerCount,
    /// `read.double.extradimensional.tps`: the server's ticks per second.
    Tps,
}

impl ExtraDimensionalAspect {
    /// Every aspect this slice carries.
    pub const ALL: [ExtraDimensionalAspect; 2] = [
        ExtraDimensionalAspect::PlayerCount,
        ExtraDimensionalAspect::Tps,
    ];

    /// The aspect a saved name selects; `None` for any other name (including
    /// `none`).
    pub fn from_name(name: &str) -> Option<ExtraDimensionalAspect> {
        match name {
            "playercount" => Some(ExtraDimensionalAspect::PlayerCount),
            "tps" => Some(ExtraDimensionalAspect::Tps),
            _ => None,
        }
    }

    /// The saved name of this aspect (the cable's `aspect_<face>` value).
    pub fn name(self) -> &'static str {
        match self {
            ExtraDimensionalAspect::PlayerCount => "playercount",
            ExtraDimensionalAspect::Tps => "tps",
        }
    }
}

/// The exact Extra-Dimensional Reader integer reading: the online server player
/// count (upstream's `server.getPlayerCount()`), shared by every dimension. The
/// double `tps` has no integer channel reading (`0`).
#[must_use]
pub fn extra_dimensional_reading(aspect: ExtraDimensionalAspect, players: usize) -> u64 {
    match aspect {
        ExtraDimensionalAspect::PlayerCount => players as u64,
        ExtraDimensionalAspect::Tps => 0,
    }
}

/// The redstone level an exact Extra-Dimensional reading gives a cable
/// network: the integer through the writer's 0..15 clamp.
#[must_use]
pub fn extra_dimensional_redstone_level(reading: u64) -> u8 {
    reading.min(15) as u8
}

/// The server's ticks per second as the Extra-Dimensional Reader's `tps`
/// aspect reports it (upstream's `AspectReadDoubleExtraDimensionalTps`, "the
/// average number of ticks per second over all worlds"): the pin's
/// `ConfigServerHost::tick_stats()` gives the server's tick rate and the
/// average milliseconds a tick took lately, and the ticks a second it keeps up
/// is the rate, or `1000 / mspt` when that is lower. With no tick recorded yet
/// (`mspt <= 0`) the rate stands.
#[must_use]
pub fn extra_dimensional_tps(rate: f32, mspt: f64) -> f64 {
    let rate = f64::from(rate);
    if mspt > 0.0 && mspt.is_finite() {
        rate.min(1000.0 / mspt)
    } else {
        rate
    }
}

/// An Effect Writer aspect: the potion effect the writer applies to the living
/// entity on its face. Upstream's `Aspects.Write.Effect` binds one particle
/// type per aspect; this port's slice carries the effect family through the
/// pin's living surface (`living_add_effect`, `living_effect`,
/// `living_potion_affected`), starting with `speed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectAspect {
    /// `minecraft:speed`: Speed I for the channel's duration.
    Speed,
}

impl EffectAspect {
    /// Every aspect this slice carries.
    pub const ALL: [EffectAspect; 1] = [EffectAspect::Speed];

    /// The aspect a saved name selects; `None` for any other name (including
    /// `none`).
    pub fn from_name(name: &str) -> Option<EffectAspect> {
        match name {
            "speed" => Some(EffectAspect::Speed),
            _ => None,
        }
    }

    /// The saved name of this aspect (the cable's `aspect_<face>` value).
    pub fn name(self) -> &'static str {
        match self {
            EffectAspect::Speed => "speed",
        }
    }

    /// The full registry id of the effect this aspect applies.
    pub fn effect_id(self) -> &'static str {
        match self {
            EffectAspect::Speed => "minecraft:speed",
        }
    }
}

/// The ticks one redstone level of the channel applies an effect for: ten
/// seconds per level. Upstream's writer hands the bound value to its effect
/// sink; the channel is this port's value, so its integer is the duration.
pub const EFFECT_TICKS_PER_LEVEL: i32 = 200;

/// The duration the Effect Writer gives its effect at `channel`: none at 0
/// (the differential's absent side), else the channel times
/// [`EFFECT_TICKS_PER_LEVEL`].
#[must_use]
pub fn effect_duration(channel: u8) -> Option<i32> {
    if channel == 0 {
        None
    } else {
        Some(i32::from(channel) * EFFECT_TICKS_PER_LEVEL)
    }
}

/// A Block Reader aspect: the part of upstream's `Aspects.Read.Block` this port
/// carries. The block's position and the light there are integers and the
/// block-presence boolean becomes 15/0, all of which fit the network's redstone
/// channel; `dimension` and `biome` read strings, carried as typed values
/// ([`block_text_reading`]) with no redstone level; the block object and its NBT
/// are object/NBT values, which need the variable system's typed values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockAspect {
    /// `read.integer.block.posx`: the target block's x coordinate.
    PosX,
    /// `read.integer.block.posy`: the target block's y coordinate.
    PosY,
    /// `read.integer.block.posz`: the target block's z coordinate.
    PosZ,
    /// `read.integer.block.light`: the target block's brightest local light.
    Light,
    /// `read.boolean.block.block`: the target block is not air.
    Block,
    /// `read.string.block.dimension`: the level's dimension id
    /// (`world.dimension().location().toString()`).
    Dimension,
    /// `read.string.block.biome`: the biome key at the target.
    Biome,
}

impl BlockAspect {
    /// Every aspect this slice carries, in the order `info` lists them.
    pub const ALL: [BlockAspect; 7] = [
        BlockAspect::PosX,
        BlockAspect::PosY,
        BlockAspect::PosZ,
        BlockAspect::Light,
        BlockAspect::Block,
        BlockAspect::Dimension,
        BlockAspect::Biome,
    ];

    /// The aspect a saved aspect name selects; `None` for a name this slice does
    /// not carry (including `none`, a face that never had one chosen).
    pub fn from_name(name: &str) -> Option<BlockAspect> {
        match name {
            "posx" => Some(BlockAspect::PosX),
            "posy" => Some(BlockAspect::PosY),
            "posz" => Some(BlockAspect::PosZ),
            "light" => Some(BlockAspect::Light),
            "block" => Some(BlockAspect::Block),
            "dimension" => Some(BlockAspect::Dimension),
            "biome" => Some(BlockAspect::Biome),
            _ => None,
        }
    }

    /// The saved name of this aspect (the cable's `aspect_<face>` value).
    pub fn name(self) -> &'static str {
        match self {
            BlockAspect::PosX => "posx",
            BlockAspect::PosY => "posy",
            BlockAspect::PosZ => "posz",
            BlockAspect::Light => "light",
            BlockAspect::Block => "block",
            BlockAspect::Dimension => "dimension",
            BlockAspect::Biome => "biome",
        }
    }
}

/// What a Block Reader samples from the block on its face: the target's
/// position, its brightest local light and whether it is not air. The support
/// module fills it from the level; the rules here stay free of game access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockView {
    /// The target block's position (upstream's `PartTarget.getTarget().getPos()`).
    pub pos: Pos,
    /// The brightest local light at the target, 0 to 15
    /// (`Level.getMaxLocalRawBrightness`).
    pub light: u8,
    /// Whether the target block is not `minecraft:air` (upstream's
    /// `getBlock() != Blocks.AIR`).
    pub non_air: bool,
}

/// What a Block Reader's string aspects sample: the level's dimension id and the
/// biome key at the target position. The support module fills it from the level;
/// the rules here stay free of game access. (Unlike [`BlockView`] this is not
/// `Copy`: the two readings are text.)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockTextView {
    /// The level's dimension id, `minecraft:the_end`
    /// (`world.dimension().location().toString()`).
    pub dimension: String,
    /// The biome key at the target (`Level.getBiome(pos)`), `None` when the level
    /// has no biome there (an unloaded position).
    pub biome: Option<String>,
}

/// The exact integer a Block Reader aspect reads from `view`: upstream's
/// `BlockPos::getX`/`getY`/`getZ`, `getMaxLocalRawBrightness`, and the block
/// boolean as 15/0. A string aspect has no integer reading: it reads 0 here
/// (upstream has no string-to-redstone conversion) and its text is
/// [`block_text_reading`]. The channel clamps it to 0..15; `info` reports it
/// exact.
#[must_use]
pub fn block_reading(aspect: BlockAspect, view: BlockView) -> i64 {
    match aspect {
        BlockAspect::PosX => i64::from(view.pos[0]),
        BlockAspect::PosY => i64::from(view.pos[1]),
        BlockAspect::PosZ => i64::from(view.pos[2]),
        BlockAspect::Light => i64::from(view.light),
        BlockAspect::Block => {
            if view.non_air {
                i64::from(BOOLEAN_LEVEL)
            } else {
                0
            }
        }
        // A string aspect has no integer value and no upstream redstone
        // conversion (the writer's value aspects are boolean and integer only):
        // its channel contribution is 0 and its text is `block_text_reading`.
        BlockAspect::Dimension | BlockAspect::Biome => 0,
    }
}

/// The exact text a Block Reader string aspect reads from `view`: the level's
/// dimension id or the biome key at the target (the empty string when the level
/// has no biome there). `None` for a channel aspect, whose value is an integer.
#[must_use]
pub fn block_text_reading(aspect: BlockAspect, view: &BlockTextView) -> Option<&str> {
    match aspect {
        BlockAspect::Dimension => Some(view.dimension.as_str()),
        BlockAspect::Biome => Some(view.biome.as_deref().unwrap_or_default()),
        _ => None,
    }
}

/// The redstone level an exact Block Reader reading gives a cable network: the
/// value clamped to 0..15 (a coordinate far outside it clamps, the light is
/// already 0..15, and the boolean is 15/0).
pub fn block_redstone_level(exact: i64) -> u8 {
    exact.clamp(0, 15) as u8
}

/// The crystalized menril block's id (upstream
/// `BlockCrystalizedMenrilBlockConfig`, strength 1.5, snow sound).
pub const CRYSTALIZED_MENRIL_BLOCK_ID: &str = "integrateddynamics:crystalized_menril_block";

/// The crystalized menril chunk id (the mechanical menril squeeze's
/// guaranteed output, `mechanical_squeezer/base/menril_resin_logs.json`).
pub const CRYSTALIZED_MENRIL_CHUNK_ID: &str = "integrateddynamics:crystalized_menril_chunk";

/// Crystalized menril chunks in one crystalized menril block: upstream's
/// crafting cycle (9 chunks shaped into the block; the block shapelessly
/// back into 9 chunks).
pub const MENRIL_CHUNKS_PER_BLOCK: u32 = 9;

/// The Energy Battery's default capacity in FE (upstream
/// `BlockEnergyBatteryConfig.capacity`).
pub const BATTERY_CAPACITY: i32 = 1_000_000;

/// The most energy an Energy Battery releases in one call at `capacity`:
/// upstream's `getEnergyPerTick` - `max(capacity / 2000, 2000)`
/// (`BlockEnergyBatteryConfig.energyRateCapacityFraction` / `minEnergyRate`).
pub fn battery_energy_per_tick(capacity: i32) -> i32 {
    (capacity / 2_000).max(2_000)
}

/// The energy a powered Energy Battery exports in one tick: upstream's
/// `BlockEntityEnergyBattery.Ticker` pushes `min(getEnergyPerTick(), stored)`
/// at its neighbours whenever one of them powers it with a redstone signal,
/// then takes exactly what they accepted back out of its own storage
/// (`BlockEntityEnergyBattery.java:173-179`, with the fill/extract pair in
/// `addEnergy`/`extractEnergy` at `:145-164`). No signal, or nothing stored,
/// exports nothing.
pub fn battery_export_amount(stored: i32, capacity: i32, powered: bool) -> i32 {
    if powered {
        stored
            .clamp(0, capacity)
            .min(battery_energy_per_tick(capacity))
    } else {
        0
    }
}

/// The charge a broken Energy Battery carries on its item: its saved charge
/// clamped to its buffer, or nothing when it is empty. Upstream's
/// `copy_energy_battery_data` loot function moves the stored energy onto the
/// drop, and an empty battery's item carries nothing (the tank's rule).
pub fn battery_carried_energy(stored: i32, capacity: i32) -> Option<i32> {
    let kept = battery_restored_energy(stored, capacity);
    (kept > 0).then_some(kept)
}

/// The charge a placed Energy Battery keeps: the carried payload clamped to
/// the declared buffer, as `FluidTank.setFluid` clamps a loaded amount. A
/// payload from a denser stack or another build cannot exceed this block's
/// capacity, and a negative one is empty.
pub fn battery_restored_energy(saved: i32, capacity: i32) -> i32 {
    saved.clamp(0, capacity)
}

/// The Coal Generator's generation rate in FE per tick: upstream's
/// `BlockEntityCoalGenerator.ENERGY_PER_TICK` and its config default
/// `energyPerTick` (`BlockEntityCoalGeneratorConfig`).
pub const GENERATOR_FE_PER_TICK: i32 = 20;

/// Vanilla coal's smelting fuel duration in ticks (`getBurnTime(SMELTING)`,
/// upstream's fuel read): the glue resolves the live value from the pin's
/// `item_burn_time` and falls back to this.
pub const COAL_BURN_TICKS: i32 = 1600;

/// The Coal Generator buffer's capacity in FE: exactly one coal's generation
/// (20 FE/tick x 1600 ticks). Upstream stores no energy (it pushes each tick's
/// 20 FE to its network or neighbours and its storage reads 0); this slice's
/// declared buffer is the brief's minimum shape, so the capacity is derived
/// from upstream's own constants rather than invented.
pub const GENERATOR_CAPACITY: i32 = GENERATOR_FE_PER_TICK * COAL_BURN_TICKS;

/// The Coal Generator fuel slot's stack cap: upstream's one-slot inventory
/// (`INVENTORY_SIZE = 1`) at the vanilla stack size of 64.
pub const GENERATOR_FUEL_MAX: i32 = 64;

/// The Squeezer tank's capacity in millibuckets: upstream's
/// `SingleUseTank(FluidHelpers.BUCKET_VOLUME)` (BlockEntitySqueezer:74).
pub const SQUEEZER_TANK_CAPACITY_MB: u32 = 1000;

/// Menril resin yielded by one menril log in the squeezer
/// (`recipe/squeezer/base/menril_resin_logs.json`: 1000 mB per log).
pub const RESIN_PER_MENRIL_LOG_MB: u32 = 1000;

/// The menril resin fluid id (`RegistryEntries.FLUID_MENRIL_RESIN`).
pub const MENRIL_RESIN_ID: &str = "integrateddynamics:menril_resin";

/// The menril log item id: the base Squeezer's menril resin input.
pub const MENRIL_LOG_ID: &str = "integrateddynamics:menril_log";

/// The liquid chorus fluid id (`RegistryEntries.FLUID_LIQUID_CHORUS`).
pub const LIQUID_CHORUS_ID: &str = "integrateddynamics:liquid_chorus";

/// Popped chorus fruit item id (`recipe/squeezer/base/liquid_chorus.json`).
pub const POPPED_CHORUS_FRUIT_ID: &str = "minecraft:popped_chorus_fruit";

/// Proto chorus item id (`recipe/squeezer/base/liquid_chorus_proto.json`).
pub const PROTO_CHORUS_ID: &str = "integrateddynamics:proto_chorus";

/// Liquid chorus bucket item id carried beside the fluid declaration.
pub const BUCKET_LIQUID_CHORUS_ID: &str = "integrateddynamics:bucket_liquid_chorus";

/// Liquid chorus yielded by one popped chorus fruit or one proto chorus
/// (`recipe/squeezer/base/liquid_chorus*.json`: 125 mB).
pub const CHORUS_MB_PER_SQUEEZE: u32 = 125;

/// Liquid chorus one crystalized chorus block consumes
/// (`recipe/drying_basin/base/crystalized_chorus_block.json`: 1000 mB).
pub const CHORUS_MB_PER_CRYSTALIZED_BLOCK: u32 = 1000;

/// Ticks the chorus drying recipe takes (the same recipe's `duration: 300`).
pub const CRYSTALIZED_CHORUS_DRY_TICKS: u32 = 300;

/// The menril sapling block id (upstream `BlockMenrilSaplingConfig`).
pub const MENRIL_SAPLING_ID: &str = "integrateddynamics:menril_sapling";

/// The menril leaves block id (upstream `BlockMenrilLeavesConfig`).
pub const MENRIL_LEAVES_ID: &str = "integrateddynamics:menril_leaves";

/// The menril tree's base trunk height at its minimum
/// (`tree_menril.json` `base_height: 5`; the placer draws base + two
/// 0..=2 randoms, and only the minimum is carried - recorded deviation).
pub const MENRIL_TREE_BASE_HEIGHT: i32 = 5;

/// The menril tree's wider-trunk height (`tree_menril.json`
/// `trunk_height_wider: 3`).
pub const MENRIL_TREE_WIDER_HEIGHT: i32 = 3;

/// Logs in one minimum menril tree: 8 centre (5 base + 3 wider), the
/// 4-cell stump cross, and 4 arms on each of the 3 wider levels.
pub const MENRIL_TREE_LOG_COUNT: usize = 24;

/// Leaves in one minimum menril tree: foliage rows of radius
/// 1/2/2/2/2/1 (corners skipped at every radius, centre excluded, log
/// cells excluded): two plus-shaped rows of 4, one full row of 20, and
/// three wider rows of 16 (their arm cells are logs).
pub const MENRIL_TREE_LEAF_COUNT: usize = 76;

/// The menril wood-set block ids landed in slice 10 (jar blockstates and
/// lang: planks, its stairs and slab, door, fence and fence gate, the
/// stripped and filled log variants, both wood variants, and the two
/// floor torches), plus the two wall torches landed in slice 27 with the
/// pin's standing/wall pair.
pub const MENRIL_WOODSET_BLOCKS: &[&str] = &[
    "integrateddynamics:menril_planks",
    "integrateddynamics:menril_planks_stairs",
    "integrateddynamics:menril_slab",
    "integrateddynamics:menril_door",
    "integrateddynamics:menril_fence",
    "integrateddynamics:menril_fence_gate",
    "integrateddynamics:menril_log_stripped",
    "integrateddynamics:menril_wood",
    "integrateddynamics:menril_wood_stripped",
    "integrateddynamics:menril_log_filled",
    "integrateddynamics:menril_torch",
    "integrateddynamics:menril_torch_stone",
    "integrateddynamics:menril_torch_wall",
    "integrateddynamics:menril_torch_stone_wall",
];

/// The menril berries item id (upstream `ItemMenrilBerriesConfig`; the jar
/// carries no berry-bush block, so the item is the whole surface).
pub const MENRIL_BERRIES_ID: &str = "integrateddynamics:menril_berries";

/// Whether `block_id` is a landed menril wood-set block; anything else -
/// an invented id - is refused by name.
pub fn menril_woodset_block(block_id: &str) -> Option<&'static str> {
    MENRIL_WOODSET_BLOCKS
        .iter()
        .copied()
        .find(|id| *id == block_id)
}

/// The light level a landed menril torch block declares: the vanilla
/// torch level on the `minecraft:torch`/`minecraft:wall_torch` template
/// routes.
pub fn menril_torch_light(block_id: &str) -> Option<u8> {
    match block_id {
        "integrateddynamics:menril_torch"
        | "integrateddynamics:menril_torch_stone"
        | "integrateddynamics:menril_torch_wall"
        | "integrateddynamics:menril_torch_stone_wall" => Some(14),
        _ => None,
    }
}

/// The crystalized menril variant block ids landed in slice 22 (jar
/// blockstates, models, loot tables, recipes and lang): the block's slab and
/// stairs, and the brick's block, slab and stairs. The parent
/// `crystalized_menril_block` was carried in slice 14 and is not a variant;
/// the jar's `crystalized_chorus_*` family has its own table
/// ([`CRYSTALIZED_CHORUS_VARIANTS`]).
pub const CRYSTALIZED_MENRIL_VARIANTS: &[&str] = &[
    "integrateddynamics:crystalized_menril_block_slab",
    "integrateddynamics:crystalized_menril_block_stairs",
    "integrateddynamics:crystalized_menril_brick",
    "integrateddynamics:crystalized_menril_brick_slab",
    "integrateddynamics:crystalized_menril_brick_stairs",
];

/// Whether `block_id` is a landed crystalized menril variant block; the
/// parent block, every chorus family id and anything else are refused.
pub fn crystalized_menril_variant(block_id: &str) -> Option<&'static str> {
    CRYSTALIZED_MENRIL_VARIANTS
        .iter()
        .copied()
        .find(|id| *id == block_id)
}

/// The crystalized chorus block id (slice 23 block, slice 24 drying output).
pub const CRYSTALIZED_CHORUS_BLOCK_ID: &str = "integrateddynamics:crystalized_chorus_block";

/// The crystalized chorus chunk id (the mechanical chorus squeeze's
/// guaranteed output, `mechanical_squeezer/base/liquid_chorus*.json`).
pub const CRYSTALIZED_CHORUS_CHUNK_ID: &str = "integrateddynamics:crystalized_chorus_chunk";

/// The crystalized chorus variant block ids landed in slice 23 (jar
/// blockstates, models, loot tables, recipes and lang): the block and its
/// slab and stairs, and the brick and its slab and stairs. Unlike the menril
/// family, the jar ships no separate parent for this family, so all six ids
/// are carried together.
pub const CRYSTALIZED_CHORUS_VARIANTS: &[&str] = &[
    "integrateddynamics:crystalized_chorus_block",
    "integrateddynamics:crystalized_chorus_block_slab",
    "integrateddynamics:crystalized_chorus_block_stairs",
    "integrateddynamics:crystalized_chorus_brick",
    "integrateddynamics:crystalized_chorus_brick_slab",
    "integrateddynamics:crystalized_chorus_brick_stairs",
];

/// Whether `block_id` is a landed crystalized chorus variant block; anything
/// else - including every menril family id - is refused.
pub fn crystalized_chorus_variant(block_id: &str) -> Option<&'static str> {
    CRYSTALIZED_CHORUS_VARIANTS
        .iter()
        .copied()
        .find(|id| *id == block_id)
}

/// What one random tick does to a menril sapling (vanilla `SaplingBlock`:
/// stage 0 advances, stage 1 grows the grower's feature).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaplingRandomTick {
    /// Advance the stage property to 1.
    AdvanceStage,
    /// Grow the menril tree over the sapling.
    GrowTree,
    /// Leave the sapling as it is.
    Hold,
}

/// The random-tick rule: off soil the sapling holds; on soil stage 0
/// advances and any later stage grows.
pub fn sapling_random_tick(stage: u8, can_grow: bool) -> SaplingRandomTick {
    if !can_grow {
        SaplingRandomTick::Hold
    } else if stage == 0 {
        SaplingRandomTick::AdvanceStage
    } else {
        SaplingRandomTick::GrowTree
    }
}

/// Whether `block_id` is soil a menril sapling stands on (vanilla sapling
/// `mayPlaceOn` soils: dirt-family blocks).
pub fn menril_soil_ok(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:dirt"
            | "minecraft:grass_block"
            | "minecraft:coarse_dirt"
            | "minecraft:rooted_dirt"
            | "minecraft:podzol"
            | "minecraft:mycelium"
            | "minecraft:mud"
            | "minecraft:moss_block"
    )
}

/// Whether a menril sapling at a cell can grow: soil below it, and -
/// upstream's trunk placer refuses the whole tree otherwise
/// (`TrunkPlacerMenril:49-54`) - grass-or-dirt under all four stump sides.
pub fn menril_can_grow(below: &str, stump_sides_are_soil: bool) -> bool {
    stump_sides_are_soil && menril_soil_ok(below)
}

/// One minimum menril tree's cells, relative to the sapling's cell:
/// the trunk/stump logs and the foliage leaves (air-only at growth).
pub struct MenrilTree {
    /// Log cells, stump cross first grown over the sapling cell itself.
    pub logs: Vec<Pos>,
    /// Leaf cells around the wider trunk's top.
    pub leaves: Vec<Pos>,
}

/// The minimum menril tree at `base` (the sapling's cell), following
/// `TrunkPlacerMenril`/`FoliagePlacerMenril` at `tree_menril.json`'s
/// minimum parameters: stump and wider crosses, base trunk, then six
/// foliage rows (radius 1, 2, 2, 2, 2, 1) from the attachment eight
/// above the base, corners and log cells excluded.
pub fn menril_tree_at(base: Pos) -> MenrilTree {
    let [x, y, z] = base;
    let mut logs = Vec::with_capacity(MENRIL_TREE_LOG_COUNT);
    for dy in 0..(MENRIL_TREE_BASE_HEIGHT + MENRIL_TREE_WIDER_HEIGHT) {
        logs.push([x, y + dy, z]);
    }
    let cross = [[1, 0], [-1, 0], [0, 1], [0, -1]];
    for dy in std::iter::once(0)
        .chain(MENRIL_TREE_BASE_HEIGHT..(MENRIL_TREE_BASE_HEIGHT + MENRIL_TREE_WIDER_HEIGHT))
    {
        for [dx, dz] in cross {
            logs.push([x + dx, y + dy, z + dz]);
        }
    }
    let top = MENRIL_TREE_BASE_HEIGHT + MENRIL_TREE_WIDER_HEIGHT;
    let mut leaves = Vec::with_capacity(MENRIL_TREE_LEAF_COUNT);
    let rows: [(i32, i32); 6] = [
        (top, 1),
        (top - 1, 2),
        (top - 2, 2),
        (top - 3, 2),
        (top - 4, 2),
        (top - 5, 1),
    ];
    for (dy, radius) in rows {
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                if dx == 0 && dz == 0 {
                    continue;
                }
                if dx.abs() == radius && dz.abs() == radius {
                    continue;
                }
                let cell = [x + dx, y + dy, z + dz];
                if logs.contains(&cell) {
                    continue;
                }
                leaves.push(cell);
            }
        }
    }
    MenrilTree { logs, leaves }
}

/// A fluid carried by the base Squeezer / Drying Basin chain.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProcessFluid {
    /// An empty tank (`minecraft:empty`).
    #[default]
    Empty,
    /// Menril resin (`integrateddynamics:menril_resin`).
    MenrilResin,
    /// Liquid chorus (`integrateddynamics:liquid_chorus`, slice 24).
    LiquidChorus,
}

impl ProcessFluid {
    /// The fluid a saved tank/readout string names; `None` for unknown ids.
    pub fn from_id(id: &str) -> Option<ProcessFluid> {
        match id {
            "minecraft:empty" => Some(ProcessFluid::Empty),
            MENRIL_RESIN_ID => Some(ProcessFluid::MenrilResin),
            LIQUID_CHORUS_ID => Some(ProcessFluid::LiquidChorus),
            _ => None,
        }
    }

    /// The saved fluid id (`minecraft:empty` for an empty tank).
    pub fn id(self) -> &'static str {
        match self {
            ProcessFluid::Empty => "minecraft:empty",
            ProcessFluid::MenrilResin => MENRIL_RESIN_ID,
            ProcessFluid::LiquidChorus => LIQUID_CHORUS_ID,
        }
    }
}

/// One base Squeezer recipe: input item -> fluid + millibuckets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SqueezeRecipe {
    /// The fluid the input yields.
    pub fluid: ProcessFluid,
    /// The millibuckets yielded.
    pub amount_mb: u32,
}

/// The base Squeezer recipe for `item_id`, or `None` when no carried recipe
/// matches. Menril log yields 1000 mB menril resin; popped chorus fruit and
/// proto chorus each yield 125 mB liquid chorus (the jar's base squeezer
/// recipes; the mechanical variants stay menril-only in this slice).
pub fn squeeze_recipe(item_id: &str) -> Option<SqueezeRecipe> {
    match item_id {
        MENRIL_LOG_ID => Some(SqueezeRecipe {
            fluid: ProcessFluid::MenrilResin,
            amount_mb: RESIN_PER_MENRIL_LOG_MB,
        }),
        POPPED_CHORUS_FRUIT_ID | PROTO_CHORUS_ID => Some(SqueezeRecipe {
            fluid: ProcessFluid::LiquidChorus,
            amount_mb: CHORUS_MB_PER_SQUEEZE,
        }),
        _ => None,
    }
}

/// One base Drying Basin recipe: input fluid + millibuckets over ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DryRecipe {
    /// The fluid the recipe consumes.
    pub input: ProcessFluid,
    /// The millibuckets consumed.
    pub amount_mb: u32,
    /// The ticks the recipe takes.
    pub ticks: u32,
    /// The item one completion yields.
    pub output_item: &'static str,
}

/// The base Drying Basin recipe for `fluid`, or `None` when the tank holds no
/// carried recipe fluid. Menril resin drains 1000 mB over 150 ticks into a
/// crystalized menril block; liquid chorus drains 1000 mB over 300 ticks
/// into a crystalized chorus block (the jar's base drying_basin recipes).
pub fn drying_recipe(fluid: ProcessFluid) -> Option<DryRecipe> {
    match fluid {
        ProcessFluid::MenrilResin => Some(DryRecipe {
            input: ProcessFluid::MenrilResin,
            amount_mb: RESIN_MB_PER_CRYSTALIZED_BLOCK,
            ticks: CRYSTALIZED_DRY_TICKS,
            output_item: CRYSTALIZED_MENRIL_BLOCK_ID,
        }),
        ProcessFluid::LiquidChorus => Some(DryRecipe {
            input: ProcessFluid::LiquidChorus,
            amount_mb: CHORUS_MB_PER_CRYSTALIZED_BLOCK,
            ticks: CRYSTALIZED_CHORUS_DRY_TICKS,
            output_item: CRYSTALIZED_CHORUS_BLOCK_ID,
        }),
        ProcessFluid::Empty => None,
    }
}

/// How much faster the mechanical machines work than the unpowered base
/// ones: 150 base ticks are 15 mechanical ones and 300 are 30 (the jar's
/// mechanical_drying_basin recipes carry `duration: 15` and `30` where the
/// drying_basin twins carry `150` and `300`).
pub const MECH_SPEED_FACTOR: u32 = 10;

/// The mechanical Drying Basin recipe for `fluid`: the base recipe at the
/// mechanical tenfold speed, so menril resin dries in 15 powered ticks and
/// liquid chorus in 30 (`mechanical_drying_basin/base/*.json`).
pub fn mech_drying_recipe(fluid: ProcessFluid) -> Option<DryRecipe> {
    drying_recipe(fluid).map(|recipe| DryRecipe {
        ticks: recipe.ticks / MECH_SPEED_FACTOR,
        ..recipe
    })
}

/// The item a Mechanical Squeezer works: the identity of its input slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SqueezeInput {
    /// A menril log (`integrateddynamics:menril_log`).
    #[default]
    MenrilLog,
    /// A popped chorus fruit (`minecraft:popped_chorus_fruit`).
    PoppedChorusFruit,
    /// A proto chorus (`integrateddynamics:proto_chorus`).
    ProtoChorus,
}

impl SqueezeInput {
    /// The item an id names, or `None` when the Mechanical Squeezer has no
    /// recipe for it.
    pub fn from_id(id: &str) -> Option<SqueezeInput> {
        match id {
            MENRIL_LOG_ID => Some(SqueezeInput::MenrilLog),
            POPPED_CHORUS_FRUIT_ID => Some(SqueezeInput::PoppedChorusFruit),
            PROTO_CHORUS_ID => Some(SqueezeInput::ProtoChorus),
            _ => None,
        }
    }

    /// The item's id.
    pub fn id(self) -> &'static str {
        match self {
            SqueezeInput::MenrilLog => MENRIL_LOG_ID,
            SqueezeInput::PoppedChorusFruit => POPPED_CHORUS_FRUIT_ID,
            SqueezeInput::ProtoChorus => PROTO_CHORUS_ID,
        }
    }

    /// The jar's mechanical squeezer recipe for this item.
    pub fn recipe(self) -> MechSqueezeRecipe {
        match self {
            SqueezeInput::MenrilLog => MechSqueezeRecipe {
                fluid: ProcessFluid::MenrilResin,
                amount_mb: RESIN_PER_MENRIL_LOG_MB,
                chunks_item: ChunkItem::CrystalizedMenrilChunk,
                guaranteed_chunks: GUARANTEED_CHUNKS_PER_MECH_SQUEEZE,
                ticks: MECH_SQUEEZE_TICKS,
            },
            SqueezeInput::PoppedChorusFruit => MechSqueezeRecipe {
                fluid: ProcessFluid::LiquidChorus,
                amount_mb: CHORUS_MB_PER_SQUEEZE,
                chunks_item: ChunkItem::CrystalizedChorusChunk,
                guaranteed_chunks: 2,
                ticks: MECH_SQUEEZE_TICKS,
            },
            // The proto recipe ships two 50%-chance chunks only; chance
            // outputs are not carried, so nothing is guaranteed.
            SqueezeInput::ProtoChorus => MechSqueezeRecipe {
                fluid: ProcessFluid::LiquidChorus,
                amount_mb: CHORUS_MB_PER_SQUEEZE,
                chunks_item: ChunkItem::CrystalizedChorusChunk,
                guaranteed_chunks: 0,
                ticks: MECH_SQUEEZE_TICKS,
            },
        }
    }
}

/// The guaranteed output item of a mechanical squeeze.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChunkItem {
    /// `integrateddynamics:crystalized_menril_chunk`.
    #[default]
    CrystalizedMenrilChunk,
    /// `integrateddynamics:crystalized_chorus_chunk`.
    CrystalizedChorusChunk,
}

impl ChunkItem {
    /// The chunk item an id names, or `None` for another id.
    pub fn from_id(id: &str) -> Option<ChunkItem> {
        match id {
            CRYSTALIZED_MENRIL_CHUNK_ID => Some(ChunkItem::CrystalizedMenrilChunk),
            CRYSTALIZED_CHORUS_CHUNK_ID => Some(ChunkItem::CrystalizedChorusChunk),
            _ => None,
        }
    }

    /// The chunk item's id.
    pub fn id(self) -> &'static str {
        match self {
            ChunkItem::CrystalizedMenrilChunk => CRYSTALIZED_MENRIL_CHUNK_ID,
            ChunkItem::CrystalizedChorusChunk => CRYSTALIZED_CHORUS_CHUNK_ID,
        }
    }
}

/// One mechanical Squeezer recipe: the fluid it yields, the guaranteed
/// chunks, and how many powered ticks it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MechSqueezeRecipe {
    /// The fluid the input yields.
    pub fluid: ProcessFluid,
    /// The millibuckets yielded.
    pub amount_mb: u32,
    /// The guaranteed output chunk item.
    pub chunks_item: ChunkItem,
    /// How many chunks are guaranteed (the 50%-chance ones are not carried).
    pub guaranteed_chunks: u32,
    /// The powered ticks the recipe takes.
    pub ticks: u32,
}

/// The known crystalized block id `item_id` names, if it is one of the two
/// carried drying outputs.
pub fn crystalized_output_item(item_id: &str) -> Option<&'static str> {
    match item_id {
        CRYSTALIZED_MENRIL_BLOCK_ID => Some(CRYSTALIZED_MENRIL_BLOCK_ID),
        CRYSTALIZED_CHORUS_BLOCK_ID => Some(CRYSTALIZED_CHORUS_BLOCK_ID),
        _ => None,
    }
}

/// The fluid whose drying recipe yields `output_item` (recovers the tank's
/// fluid identity in a drained basin whose saved fluid is empty).
fn dried_fluid(output_item: Option<&'static str>) -> Option<ProcessFluid> {
    match output_item {
        Some(CRYSTALIZED_MENRIL_BLOCK_ID) => Some(ProcessFluid::MenrilResin),
        Some(CRYSTALIZED_CHORUS_BLOCK_ID) => Some(ProcessFluid::LiquidChorus),
        _ => None,
    }
}

/// One Squeezer's saved tank state: its fluid identity and amount. Upstream
/// fills it only from an empty tank (its ticker squeezes only then) and
/// pushes it to neighbours; this slice carries the fill (no push, recorded),
/// stored under the pin tank's `fluids` list by the glue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SqueezerTank {
    fluid: ProcessFluid,
    amount_mb: u32,
}

impl SqueezerTank {
    /// A tank restored from its saved menril-resin amount (a positive amount
    /// is menril resin, zero is empty), clamped to the declared range.
    pub fn load(resin_mb: i32) -> SqueezerTank {
        let amount = resin_mb.clamp(0, SQUEEZER_TANK_CAPACITY_MB as i32) as u32;
        SqueezerTank {
            fluid: if amount > 0 {
                ProcessFluid::MenrilResin
            } else {
                ProcessFluid::Empty
            },
            amount_mb: amount,
        }
    }

    /// A tank restored from its saved fluid identity and amount, clamped to
    /// the declared range. A positive amount keeps the saved fluid identity;
    /// a zero amount is an empty tank.
    pub fn load_fluid(fluid: ProcessFluid, amount_mb: i32) -> SqueezerTank {
        let amount = amount_mb.clamp(0, SQUEEZER_TANK_CAPACITY_MB as i32) as u32;
        SqueezerTank {
            fluid: if amount > 0 {
                fluid
            } else {
                ProcessFluid::Empty
            },
            amount_mb: amount,
        }
    }

    /// The fluid identity in the tank.
    pub fn fluid(&self) -> ProcessFluid {
        self.fluid
    }

    /// The fluid in the tank, in millibuckets.
    pub fn amount_mb(&self) -> u32 {
        self.amount_mb
    }

    /// The resin amount in the tank (the slice-15 name; same amount).
    pub fn resin_mb(&self) -> u32 {
        self.amount_mb
    }

    /// Squeeze one menril log into the tank: fills it with one log's resin
    /// yield when (and only when) it is empty, returning whether it did.
    pub fn squeeze_one_log(&mut self) -> bool {
        self.squeeze_item(MENRIL_LOG_ID)
    }

    /// Squeeze `item_id` into the tank when it is empty: fills it with the
    /// carried recipe's fluid and yield, returning whether it did. A nonempty
    /// tank and an item with no carried squeezer recipe leave it unchanged.
    pub fn squeeze_item(&mut self, item_id: &str) -> bool {
        if self.amount_mb > 0 {
            return false;
        }
        let Some(recipe) = squeeze_recipe(item_id) else {
            return false;
        };
        self.fluid = recipe.fluid;
        self.amount_mb = recipe.amount_mb.min(SQUEEZER_TANK_CAPACITY_MB);
        true
    }
}

/// The Drying Basin tank's capacity in millibuckets: upstream's
/// `SingleUseTank(FluidHelpers.BUCKET_VOLUME)` (BlockEntityDryingBasin:74).
pub const DRYING_BASIN_TANK_CAPACITY_MB: u32 = 1000;

/// Resin one crystalized menril block consumes
/// (`recipe/drying_basin/base/crystalized_menril_block.json`: 1000 mB).
pub const RESIN_MB_PER_CRYSTALIZED_BLOCK: u32 = 1000;

/// Ticks one drying cycle takes (the same recipe's `duration: 150`).
pub const CRYSTALIZED_DRY_TICKS: u32 = 150;

/// One Drying Basin's saved state: its fluid identity and tank amount, the
/// drying progress, and the crystalized block waiting in its output slot.
/// Upstream's ticker advances progress only while a recipe matches (full
/// tank, empty output slot here, the recipe's only form) and drains the
/// fluid into the output at completion; an unmatched tick resets progress.
/// The glue stores it beside the pin tank's `fluids` list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DryingBasin {
    fluid: ProcessFluid,
    amount_mb: u32,
    progress: u32,
    output_item: Option<&'static str>,
}

impl DryingBasin {
    /// The slice-15 constructor: menril resin amount, progress and output
    /// count (0 or 1), each clamped to its range.
    pub fn load(resin_mb: i32, progress: i32, output: i32) -> DryingBasin {
        let amount = resin_mb.clamp(0, DRYING_BASIN_TANK_CAPACITY_MB as i32) as u32;
        DryingBasin {
            fluid: if amount > 0 {
                ProcessFluid::MenrilResin
            } else {
                ProcessFluid::Empty
            },
            amount_mb: amount,
            progress: progress.clamp(0, CRYSTALIZED_DRY_TICKS as i32) as u32,
            output_item: (output > 0).then_some(CRYSTALIZED_MENRIL_BLOCK_ID),
        }
    }

    /// A basin restored from its saved fluid identity and amount, progress
    /// and output item. Progress clamps to the matched recipe's duration; the
    /// output clamps to a known crystalized block. A drained tank whose
    /// output still names a recipe's item recovers that recipe's fluid.
    pub fn load_fluid(
        fluid: ProcessFluid,
        amount_mb: i32,
        progress: i32,
        output_item: Option<&str>,
    ) -> DryingBasin {
        let amount = amount_mb.clamp(0, DRYING_BASIN_TANK_CAPACITY_MB as i32) as u32;
        let output = output_item.and_then(crystalized_output_item);
        let fluid = if amount > 0 {
            fluid
        } else {
            dried_fluid(output).unwrap_or(ProcessFluid::Empty)
        };
        let max_ticks = drying_recipe(fluid)
            .map(|recipe| recipe.ticks)
            .unwrap_or(CRYSTALIZED_DRY_TICKS);
        DryingBasin {
            fluid,
            amount_mb: amount,
            progress: progress.clamp(0, max_ticks as i32) as u32,
            output_item: output,
        }
    }

    /// The fluid identity in the tank.
    pub fn fluid(&self) -> ProcessFluid {
        self.fluid
    }

    /// The fluid in the tank, in millibuckets.
    pub fn amount_mb(&self) -> u32 {
        self.amount_mb
    }

    /// The resin amount in the tank (the slice-15 name; same amount).
    pub fn resin_mb(&self) -> u32 {
        self.amount_mb
    }

    /// The drying progress, in ticks.
    pub fn progress(&self) -> u32 {
        self.progress
    }

    /// Crystalized blocks waiting in the output slot (0 or 1).
    pub fn output(&self) -> u32 {
        u32::from(self.output_item.is_some())
    }

    /// The item waiting in the output slot, when one is there.
    pub fn output_item(&self) -> Option<&'static str> {
        self.output_item
    }

    /// Pour one bucket of resin into the empty tank (the slice-15 path).
    pub fn fill_resin(&mut self) -> bool {
        self.fill_fluid(ProcessFluid::MenrilResin)
    }

    /// Pour one recipe fill of `fluid` into the empty tank (the harness fill
    /// path; upstream fills by bucket/neighbour), returning whether it did.
    pub fn fill_fluid(&mut self, fluid: ProcessFluid) -> bool {
        if self.amount_mb > 0 {
            return false;
        }
        let Some(recipe) = drying_recipe(fluid) else {
            return false;
        };
        self.fluid = fluid;
        self.amount_mb = recipe.amount_mb.min(DRYING_BASIN_TANK_CAPACITY_MB);
        true
    }

    /// One drying tick, upstream's ticker rule: with a matching full tank and
    /// an empty output slot, advance progress; at the recipe's duration, drain
    /// the fluid into one crystalized block. Anything else resets progress.
    pub fn tick_one(&mut self) {
        let Some(recipe) = drying_recipe(self.fluid) else {
            self.progress = 0;
            return;
        };
        if self.output_item.is_some() || self.amount_mb < recipe.amount_mb {
            self.progress = 0;
            return;
        }
        if self.progress >= recipe.ticks {
            self.amount_mb -= recipe.amount_mb;
            self.output_item = Some(recipe.output_item);
            self.progress = 0;
        } else {
            self.progress += 1;
        }
    }
}

/// The mechanical machines' energy buffer capacity in FE (upstream configs:
/// `BlockMechanicalSqueezerConfig.capacity` / basin twin, both 100000).
pub const MECH_ENERGY_CAPACITY: i32 = 100_000;

/// Energy per working tick (both configs' `consumptionRate`, 80 FE).
pub const MECH_ENERGY_PER_TICK: i32 = 80;

/// Working ticks per mechanical squeeze (the menril resin recipe's
/// `duration: 15`).
pub const MECH_SQUEEZE_TICKS: u32 = 15;

/// The longest mechanical dry: liquid chorus takes the jar's
/// `duration: 30` (the base basin's 300 at the mechanical tenfold speed);
/// menril resin takes 15.
pub const MECH_MAX_DRY_TICKS: u32 = 30;

/// The mechanical squeezer tank capacity in millibuckets
/// (`SingleUseTank(BUCKET_VOLUME * 100)`).
pub const MECH_SQUEEZER_TANK_CAPACITY_MB: u32 = 100_000;

/// Guaranteed crystalized chunks per mechanical squeeze (the recipe's
/// always-on output; its two 50%-chance chunks are not carried).
pub const GUARANTEED_CHUNKS_PER_MECH_SQUEEZE: u32 = 2;

/// One Mechanical Squeezer: its internal energy buffer, its tank fluid
/// identity and amount, squeeze progress, input item and count, and emitted
/// chunk item and count. Upstream's ticker works only while the buffer can pay
/// the per-tick rate (progress held, not reset, while unpowered) and finalizes
/// at the recipe's duration, consuming one input into its fluid and guaranteed
/// chunks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MechanicalSqueezer {
    energy: i32,
    fluid: ProcessFluid,
    fluid_mb: u32,
    progress: u32,
    input_item: SqueezeInput,
    input: u32,
    output_item: ChunkItem,
    output_chunks: u32,
}

/// One Mechanical Squeezer's saved state: its internal energy buffer, its
/// tank fluid identity and amount, squeeze progress, input item and count,
/// and emitted chunk item and count. Upstream's ticker works only while the
/// buffer can pay the per-tick rate (progress held, not reset, while
/// unpowered) and finalizes at the recipe's duration, consuming one input into
/// its fluid and guaranteed chunks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MechanicalSqueezerSaved {
    /// The FE in the internal buffer.
    pub energy: i32,
    /// The tank's fluid identity.
    pub fluid: ProcessFluid,
    /// The tank's millibuckets.
    pub fluid_mb: u32,
    /// The squeeze progress in working ticks.
    pub progress: u32,
    /// The item waiting in the input slot.
    pub input_item: SqueezeInput,
    /// How many of that item wait.
    pub input: u32,
    /// The chunk item in the output slot.
    pub output_item: ChunkItem,
    /// How many chunks sit in the output slot.
    pub output_chunks: u32,
}

impl MechanicalSqueezer {
    /// A machine restored from its saved values, each clamped to its
    /// declared range (energy to the buffer, fluid to the tank, progress to a
    /// cycle, input to a vanilla stack, chunks unbounded above 0).
    pub fn load(saved: MechanicalSqueezerSaved) -> Self {
        MechanicalSqueezer {
            energy: saved.energy.clamp(0, MECH_ENERGY_CAPACITY),
            fluid: saved.fluid,
            fluid_mb: saved.fluid_mb.min(MECH_SQUEEZER_TANK_CAPACITY_MB),
            progress: saved.progress.clamp(0, MECH_SQUEEZE_TICKS),
            input_item: saved.input_item,
            input: saved.input.min(64),
            output_item: saved.output_item,
            output_chunks: saved.output_chunks,
        }
    }

    /// The energy in the internal buffer, in FE.
    pub fn energy(&self) -> i32 {
        self.energy
    }

    /// The fluid identity in the tank.
    pub fn fluid(&self) -> ProcessFluid {
        self.fluid
    }

    /// The fluid in the tank, in millibuckets.
    pub fn fluid_mb(&self) -> u32 {
        self.fluid_mb
    }

    /// The squeeze progress, in working ticks.
    pub fn progress(&self) -> u32 {
        self.progress
    }

    /// The item waiting in the input slot.
    pub fn input_item(&self) -> SqueezeInput {
        self.input_item
    }

    /// How many of that item wait in the input slot.
    pub fn input(&self) -> u32 {
        self.input
    }

    /// The chunk item in the output slot.
    pub fn output_item(&self) -> ChunkItem {
        self.output_item
    }

    /// Guaranteed chunks emitted into the output slot so far.
    pub fn output_chunks(&self) -> u32 {
        self.output_chunks
    }

    /// Receive up to `amount` FE into the buffer (upstream's
    /// `receiveEnergy`: bounded by the room left), returning how much went.
    pub fn charge(&mut self, amount: i32) -> i32 {
        let went = amount.min(MECH_ENERGY_CAPACITY - self.energy).max(0);
        self.energy += went;
        went
    }

    /// Put one `item` in the input slot; false when the slot is full or
    /// already holds another item (one slot, one item type).
    pub fn insert_input(&mut self, item: SqueezeInput) -> bool {
        if self.input >= 64 || (self.input > 0 && self.input_item != item) {
            return false;
        }
        self.input_item = item;
        self.input += 1;
        true
    }

    /// One working tick: with an input waiting, a tank that is empty or holds
    /// the recipe's fluid, room for its fluid and 80 FE to spend, drain the
    /// rate and advance; at the recipe's duration, consume the input into
    /// fluid and guaranteed chunks. Without power, room or a matching tank,
    /// hold.
    pub fn tick_one(&mut self) {
        if self.input == 0 {
            return;
        }
        let recipe = self.input_item.recipe();
        if self.fluid != ProcessFluid::Empty && self.fluid != recipe.fluid {
            return;
        }
        if self.fluid_mb + recipe.amount_mb > MECH_SQUEEZER_TANK_CAPACITY_MB {
            return;
        }
        if self.progress >= recipe.ticks {
            self.input -= 1;
            self.fluid = recipe.fluid;
            self.fluid_mb += recipe.amount_mb;
            if recipe.guaranteed_chunks > 0 {
                self.output_item = recipe.chunks_item;
                self.output_chunks += recipe.guaranteed_chunks;
            }
            self.progress = 0;
            return;
        }
        if self.energy < MECH_ENERGY_PER_TICK {
            return;
        }
        self.energy -= MECH_ENERGY_PER_TICK;
        self.progress += 1;
    }
}

/// One Mechanical Drying Basin: its internal energy buffer, its tank fluid
/// identity and amount, drying progress and output count. The powered twin of
/// `DryingBasin`: same drain-at-completion rule, at the mechanical tenfold
/// speed instead of the base durations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MechanicalDryingBasin {
    energy: i32,
    fluid: ProcessFluid,
    fluid_mb: u32,
    progress: u32,
    output: u32,
}

/// One Mechanical Drying Basin's saved state: its internal energy buffer, its
/// tank fluid identity and amount, drying progress and output count. The
/// powered twin of `DryingBasin`: same drain-at-completion rule, at the
/// mechanical tenfold speed instead of the base durations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MechanicalDryingBasinSaved {
    /// The FE in the internal buffer.
    pub energy: i32,
    /// The tank's fluid identity.
    pub fluid: ProcessFluid,
    /// The tank's millibuckets.
    pub fluid_mb: u32,
    /// The drying progress in working ticks.
    pub progress: u32,
    /// Crystalized blocks waiting in the output slot (0 or 1).
    pub output: u32,
}

impl MechanicalDryingBasin {
    /// A basin restored from its saved values, each clamped (energy to the
    /// buffer, fluid to the tank, progress to the longest cycle, output to
    /// one).
    pub fn load(saved: MechanicalDryingBasinSaved) -> Self {
        MechanicalDryingBasin {
            energy: saved.energy.clamp(0, MECH_ENERGY_CAPACITY),
            fluid: saved.fluid,
            fluid_mb: saved.fluid_mb.min(DRYING_BASIN_TANK_CAPACITY_MB),
            progress: saved.progress.clamp(0, MECH_MAX_DRY_TICKS),
            output: saved.output.clamp(0, 1),
        }
    }

    /// The energy in the internal buffer, in FE.
    pub fn energy(&self) -> i32 {
        self.energy
    }

    /// The fluid identity in the tank.
    pub fn fluid(&self) -> ProcessFluid {
        self.fluid
    }

    /// The fluid in the tank, in millibuckets.
    pub fn fluid_mb(&self) -> u32 {
        self.fluid_mb
    }

    /// The drying progress, in working ticks.
    pub fn progress(&self) -> u32 {
        self.progress
    }

    /// Crystalized blocks waiting in the output slot (0 or 1).
    pub fn output(&self) -> u32 {
        self.output
    }

    /// The item in the output slot, named by the fluid it was dried from
    /// (the tank keeps its identity after the drain; an old save with no
    /// identity falls back to the menril block).
    pub fn output_item(&self) -> Option<&'static str> {
        if self.output == 0 {
            return None;
        }
        Some(
            mech_drying_recipe(self.fluid)
                .map_or(CRYSTALIZED_MENRIL_BLOCK_ID, |recipe| recipe.output_item),
        )
    }

    /// Receive up to `amount` FE into the buffer, returning how much went.
    pub fn charge(&mut self, amount: i32) -> i32 {
        let went = amount.min(MECH_ENERGY_CAPACITY - self.energy).max(0);
        self.energy += went;
        went
    }

    /// Pour a bucket of `fluid` into the empty tank; false when the tank is
    /// not empty, an output waits, or the fluid has no mechanical recipe.
    pub fn fill_fluid(&mut self, fluid: ProcessFluid) -> bool {
        if self.fluid_mb > 0 || self.output > 0 {
            return false;
        }
        let Some(recipe) = mech_drying_recipe(fluid) else {
            return false;
        };
        self.fluid = fluid;
        self.fluid_mb = recipe.amount_mb.min(DRYING_BASIN_TANK_CAPACITY_MB);
        true
    }

    /// One working tick: with a full tank and an empty output slot, spend the
    /// rate and advance; at the recipe's duration, drain into one block.
    /// Unpowered or unmatched ticks hold progress (upstream's sleep).
    pub fn tick_one(&mut self) {
        if self.output > 0 {
            return;
        }
        let Some(recipe) = mech_drying_recipe(self.fluid) else {
            return;
        };
        if self.fluid_mb < recipe.amount_mb {
            return;
        }
        if self.progress >= recipe.ticks {
            self.fluid_mb -= recipe.amount_mb;
            self.output = 1;
            self.progress = 0;
            return;
        }
        if self.energy < MECH_ENERGY_PER_TICK {
            return;
        }
        self.energy -= MECH_ENERGY_PER_TICK;
        self.progress += 1;
    }
}

/// One Coal Generator's saved state: the FE in its declared buffer, the coal
/// waiting in its fuel slot, and the burn progress of the coal currently
/// burning. Upstream persists only the last two (`currentlyBurning` /
/// `currentlyBurningMax`); the buffer amount is this slice's deviation (see
/// the capacity note above), stored under the pin buffer's `energy` key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CoalGenerator {
    energy: i32,
    fuel: i32,
    burning: i32,
    burning_max: i32,
}

impl CoalGenerator {
    /// A generator restored from its saved values, each clamped to its
    /// declared range (energy to the capacity, fuel to the slot, burn
    /// progress to the current coal's duration).
    pub fn load(energy: i32, fuel: i32, burning: i32, burning_max: i32) -> CoalGenerator {
        let burning_max = burning_max.max(0);
        CoalGenerator {
            energy: energy.clamp(0, GENERATOR_CAPACITY),
            fuel: fuel.clamp(0, GENERATOR_FUEL_MAX),
            burning: burning.clamp(0, burning_max),
            burning_max,
        }
    }

    /// The FE stored in the buffer.
    pub fn energy(self) -> i32 {
        self.energy
    }

    /// The coal waiting in the fuel slot (the burning coal already left it).
    pub fn fuel(self) -> i32 {
        self.fuel
    }

    /// Ticks of the current coal already burned.
    pub fn burning(self) -> i32 {
        self.burning
    }

    /// The current coal's burn duration in ticks (0 when none is burning).
    pub fn burning_max(self) -> i32 {
        self.burning_max
    }

    /// Whether a coal is currently burning.
    pub fn is_burning(self) -> bool {
        self.burning < self.burning_max
    }

    /// Puts `count` coal into the fuel slot, clamped to the slot's room, and
    /// answers how many actually went in.
    pub fn insert_fuel(&mut self, count: i32) -> i32 {
        let added = count.clamp(0, GENERATOR_FUEL_MAX - self.fuel);
        self.fuel += added;
        added
    }

    /// One game tick of upstream's `Ticker`: while the buffer can take this
    /// tick's generation, a burning coal generates `GENERATOR_FE_PER_TICK` FE
    /// and advances one tick (a finished coal resets to idle); otherwise the
    /// next coal loads from the slot and generates nothing this tick. A full
    /// buffer pauses both, as upstream's `canAddEnergy` gate does.
    /// `coal_burn_ticks` is the loaded coal's smelting duration, resolved by
    /// the glue from the pin's fuel values.
    pub fn tick(&mut self, coal_burn_ticks: i32) {
        if self.energy + GENERATOR_FE_PER_TICK > GENERATOR_CAPACITY {
            return;
        }
        if self.is_burning() {
            self.burning += 1;
            self.energy += GENERATOR_FE_PER_TICK;
            if self.burning >= self.burning_max {
                self.burning = 0;
                self.burning_max = 0;
            }
        } else if self.fuel > 0 && coal_burn_ticks > 0 {
            self.fuel -= 1;
            self.burning = 0;
            self.burning_max = coal_burn_ticks;
        }
    }
}

/// One typed value held by a Variable Store: the minimum of upstream's typed
/// value layer (its integer, boolean, long, double, string and list value
/// types) that this slice carries. The value itself is stored exact (an
/// integer of 42 stays 42, a long of 3000000000 stays 3000000000, a double
/// keeps its IEEE bits, a string keeps its exact text, a list keeps every
/// element); only the redstone level a cable network reads from it clamps to
/// 0..15, as upstream's writer conversion does, and a string, a double or a
/// list has none. Every other value type (NBT, operators, item/fluid stacks)
/// stays `blocked(typed-value: value-types)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypedValue {
    /// An exact integer value.
    Integer(i64),
    /// An exact boolean value.
    Boolean(bool),
    /// An exact long value: a signed 64-bit integer (upstream's Java `long`,
    /// `Long.parseLong`/`LongTag`), distinct from the integer type above.
    Long(i64),
    /// An exact double value as its IEEE-754 bits (upstream's
    /// `ValueTypeDouble`, stored as a `DoubleTag`; the pin's own
    /// `Tag::Double(u64)` shape). Equality is bit equality.
    Double(u64),
    /// An exact string value: any text, kept unchanged (upstream's
    /// `ValueTypeString`: `StringTag` storage, exact text equality).
    String(String),
    /// An exact list value (upstream's `ValueTypeList`): a homogeneous list of
    /// carried scalar values. Upstream's list carries one element value type
    /// (`ValueTypeListProxyMaterialized`), so the elements are never mixed, and
    /// [`TypedValue::parse`] and the store decoder never nest a list inside one.
    List(Vec<TypedValue>),
}

impl TypedValue {
    /// The typed value `type_name`/`raw` name, or `None` when the type is not
    /// carried by this slice or the raw text does not parse as that type.
    pub fn parse(type_name: &str, raw: &str) -> Option<TypedValue> {
        match type_name {
            "integer" => raw.parse::<i64>().ok().map(TypedValue::Integer),
            "long" => raw.parse::<i64>().ok().map(TypedValue::Long),
            "boolean" => match raw {
                "true" => Some(TypedValue::Boolean(true)),
                "false" => Some(TypedValue::Boolean(false)),
                _ => None,
            },
            // Upstream's parseString accepts any text unchanged (the empty
            // string is its default value).
            "string" => Some(TypedValue::String(raw.to_owned())),
            // Upstream's Double.parseDouble: a Java-style double text,
            // refused on a parse failure.
            "double" => double_of(raw),
            // Upstream's list holds exactly one element value type, entered
            // here as comma-separated text.
            "list" => list_of(raw),
            _ => None,
        }
    }

    /// The saved type name of this value (`integer`, `boolean`, `long`,
    /// `double`, `string` or `list`).
    pub fn type_name(&self) -> &'static str {
        match self {
            TypedValue::Integer(_) => "integer",
            TypedValue::Boolean(_) => "boolean",
            TypedValue::Long(_) => "long",
            TypedValue::Double(_) => "double",
            TypedValue::String(_) => "string",
            TypedValue::List(_) => "list",
        }
    }

    /// The exact readout of this value, `integer:42`, `boolean:true`,
    /// `long:3000000000`, `double:1.5`, `string:hello` or `list:[1, 2, 3]`:
    /// the string the store reports, so a reader can compare the stored typed
    /// value itself, not only the redstone level it produces.
    pub fn exact_string(&self) -> String {
        match self {
            TypedValue::Integer(value) => format!("integer:{value}"),
            TypedValue::Boolean(value) => format!("boolean:{value}"),
            TypedValue::Long(value) => format!("long:{value}"),
            TypedValue::Double(bits) => format!("double:{}", f64::from_bits(*bits)),
            TypedValue::String(value) => format!("string:{value}"),
            TypedValue::List(elements) => {
                let elements: Vec<String> =
                    elements.iter().map(TypedValue::element_string).collect();
                format!("list:[{}]", elements.join(", "))
            }
        }
    }

    /// The bare rendering of one list element (`42`, `true`, `hello`), without
    /// its type prefix; a list element (never produced by [`TypedValue::parse`]
    /// or the store decoder) falls back to its exact readout.
    fn element_string(&self) -> String {
        match self {
            TypedValue::Integer(value) | TypedValue::Long(value) => value.to_string(),
            TypedValue::Boolean(value) => value.to_string(),
            TypedValue::Double(bits) => f64::from_bits(*bits).to_string(),
            TypedValue::String(value) => value.clone(),
            TypedValue::List(_) => self.exact_string(),
        }
    }

    /// The redstone level this value gives a cable network: an integer or long
    /// clamped to 0..15, a boolean as 15/0 (upstream's boolean-to-redstone
    /// rule), and 0 for a double, a string or a list, which have no redstone
    /// conversion upstream (the Redstone Writer's value aspects are boolean and
    /// integer only).
    pub fn redstone_level(&self) -> u8 {
        match self {
            TypedValue::Integer(value) | TypedValue::Long(value) => (*value).clamp(0, 15) as u8,
            TypedValue::Boolean(true) => BOOLEAN_LEVEL,
            TypedValue::Boolean(false) => 0,
            TypedValue::Double(_) | TypedValue::String(_) | TypedValue::List(_) => 0,
        }
    }
}

/// The carried double of `raw` (upstream's `Double.parseDouble`), as its IEEE
/// bits, or `None` when the text does not parse: Java trims surrounding
/// whitespace and so does this. Negative zero normalizes to positive zero,
/// matching the pin's NBT load, which normalizes it when a store reads back
/// (`horizon-core` `nbt.rs`); Java's `Double.toString` would print `-0.0`.
fn double_of(raw: &str) -> Option<TypedValue> {
    let value: f64 = raw.trim().parse().ok()?;
    // A value that displays as zero is stored as positive zero, so the exact
    // readout is the same before and after a save/load round trip.
    let value = if value == 0.0 { 0.0 } else { value };
    Some(TypedValue::Double(value.to_bits()))
}

/// The carried list value of comma-separated `raw` (`1,2,3`), or `None` when an
/// element is empty or does not read as the first element's type: upstream's
/// list holds exactly one element value type (`ValueTypeListProxyMaterialized`
/// carries it), so a mixed list is not a value, and the empty text is the empty
/// list (upstream's default).
fn list_of(raw: &str) -> Option<TypedValue> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Some(TypedValue::List(Vec::new()));
    }
    let parts: Vec<&str> = raw.split(',').map(str::trim).collect();
    let first = parts[0];
    let elements: Option<Vec<TypedValue>> = if first.parse::<i64>().is_ok() {
        parts
            .iter()
            .map(|part| part.parse::<i64>().ok().map(TypedValue::Integer))
            .collect()
    } else if first == "true" || first == "false" {
        parts
            .iter()
            .map(|part| match *part {
                "true" => Some(TypedValue::Boolean(true)),
                "false" => Some(TypedValue::Boolean(false)),
                _ => None,
            })
            .collect()
    } else if first.is_empty() {
        None
    } else {
        parts
            .iter()
            .map(|part| (!part.is_empty()).then(|| TypedValue::String((*part).to_owned())))
            .collect()
    };
    elements.map(TypedValue::List)
}

/// Apply one of upstream's unary operators to a typed value, preserving its
/// exact type: `increment`/`decrement` step a number by one
/// (`Operators.java:216-228`), `not` negates a boolean (`:140-145`).
/// `None` for a wrong-type input (upstream's `getValue` throws), an
/// overflowing step (checked here rather than wrapping), or an operator
/// this slice does not carry.
pub fn apply_operator(operator: &str, value: &TypedValue) -> Option<TypedValue> {
    match (operator, value) {
        ("increment", TypedValue::Integer(v)) => v.checked_add(1).map(TypedValue::Integer),
        ("decrement", TypedValue::Integer(v)) => v.checked_sub(1).map(TypedValue::Integer),
        ("increment", TypedValue::Long(v)) => v.checked_add(1).map(TypedValue::Long),
        ("decrement", TypedValue::Long(v)) => v.checked_sub(1).map(TypedValue::Long),
        // ValueTypeDouble.increment/decrement are plain `+ 1D` / `- 1D`:
        // a double saturates to infinity instead of overflowing.
        ("increment", TypedValue::Double(bits)) => {
            Some(TypedValue::Double((f64::from_bits(*bits) + 1.0).to_bits()))
        }
        ("decrement", TypedValue::Double(bits)) => {
            Some(TypedValue::Double((f64::from_bits(*bits) - 1.0).to_bits()))
        }
        ("not", TypedValue::Boolean(v)) => Some(TypedValue::Boolean(!*v)),
        _ => None,
    }
}

/// The direction offset of `face` in [`FACE_NAMES`] order.
pub fn face_normal(face: usize) -> [i32; 3] {
    match face {
        0 => [0, -1, 0],
        1 => [0, 1, 0],
        2 => [0, 0, -1],
        3 => [0, 0, 1],
        4 => [-1, 0, 0],
        _ => [1, 0, 0],
    }
}

/// The face whose normal is `normal` (the engine's `Direction::as_u32` order),
/// or `None` for a zero/unknown normal.
pub fn face_of_normal(normal: [i32; 3]) -> Option<usize> {
    (0..FACE_COUNT).find(|&face| face_normal(face) == normal)
}

/// A block position in the level.
pub type Pos = [i32; 3];

/// The six positions touching `pos`, in [`FACE_NAMES`] order.
pub fn neighbours(pos: Pos) -> [Pos; FACE_COUNT] {
    std::array::from_fn(|face| {
        let [dx, dy, dz] = face_normal(face);
        [pos[0] + dx, pos[1] + dy, pos[2] + dz]
    })
}

/// The connected cable set starting at `start`: `is_cable` decides whether a
/// position joins it, and at most `limit` cables are collected (a safety cap
/// against a runaway feedback loop, as upstream's network has no size limit).
///
/// Only confirmed cables are remembered and counted: the bound is a *cable*
/// count. Counting every position the walk probed instead let five non-cable
/// neighbours per cable fill the cap, so a long straight cable was cut off at a
/// fifth of the documented 1024 cables (the reviewer's finding).
pub fn collect_network(
    start: Pos,
    mut is_cable: impl FnMut(Pos) -> bool,
    limit: usize,
) -> Vec<Pos> {
    if limit == 0 || !is_cable(start) {
        return Vec::new();
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut queue = std::collections::VecDeque::new();
    seen.insert(start);
    queue.push_back(start);
    let mut out = Vec::new();
    while let Some(pos) = queue.pop_front() {
        if out.len() >= limit {
            break;
        }
        out.push(pos);
        for next in neighbours(pos) {
            if seen.len() >= limit {
                break;
            }
            if seen.contains(&next) || !is_cable(next) {
                continue;
            }
            seen.insert(next);
            queue.push_back(next);
        }
    }
    out
}

/// The channel value a set of reader readings yields: the strongest reading
/// clamped to a redstone level. Upstream binds one variable per reader; this
/// slice has one integer channel per cable network.
pub fn channel_value(readings: &[i32]) -> u8 {
    readings.iter().copied().max().unwrap_or(0).clamp(0, 15) as u8
}

/// The weak redstone signal the cable gives on `face`: the channel value on a
/// writer face, zero everywhere else. Upstream's writer aspect is weak by
/// default (`direct = false`); a strong answer is not carried in this slice.
pub fn signal_for_face(parts: PartSlots, value: u8, face: usize, direct: bool) -> i32 {
    if direct {
        return 0;
    }
    match parts.get(face) {
        Some(Part::Writer) => i32::from(value.min(15)),
        _ => 0,
    }
}

/// Whether the cable is a redstone signal source at all (it has a writer).
pub fn is_signal_source(parts: PartSlots) -> bool {
    parts.has_writer()
}

/// The cable's part status: a cable with a part (reader or writer) is active
/// while the network carries a non-zero value, as upstream's bound part is
/// active while its aspect reads or writes.
pub fn status_for(parts: PartSlots, value: u8) -> Status {
    if parts.has_part() && value > 0 {
        Status::Active
    } else {
        Status::Inactive
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_names_round_trip() {
        for part in [Part::None, Part::Reader, Part::Writer] {
            assert_eq!(Part::from_name(part.name()), Some(part));
        }
        assert_eq!(Part::from_name("display"), None);
    }

    #[test]
    fn a_world_reader_is_a_known_part() {
        // Upstream's `PartTypeWorldReader` is placed like any other part item; the cable's
        // state table must name it, or `/setblock` and the item click cannot place one.
        assert!(
            Part::from_name("world_reader").is_some(),
            "the cable's state must accept a world reader"
        );
    }

    #[test]
    fn a_world_reader_keeps_its_cable_active() {
        // `status_for` counts a writer or a redstone reader as "has a part". A world reader is
        // a part too: upstream's `PartStateWriterBase` shows active while its aspect reads.
        assert_eq!(
            status_for(PartSlots::new().with(2, Part::WorldReader), 12),
            Status::Active,
            "a cable carrying only a world reader still has a part"
        );
    }

    #[test]
    fn the_nine_world_aspects_round_trip_their_names() {
        let names: Vec<&str> = WorldAspect::ALL
            .iter()
            .map(|aspect| aspect.name())
            .collect();
        assert_eq!(
            names,
            vec![
                "light",
                "weather_clear",
                "weather_raining",
                "weather_thunder",
                "isday",
                "isnight",
                "time",
                "totaltime",
                "daytime"
            ]
        );
        for aspect in WorldAspect::ALL {
            assert_eq!(WorldAspect::from_name(aspect.name()), Some(aspect));
        }
        // The aspects that need value types the store does not carry do not parse here.
        assert_eq!(WorldAspect::from_name("players"), None);
        assert_eq!(WorldAspect::from_name("none"), None);
    }

    #[test]
    fn a_world_long_aspect_keeps_its_exact_value_and_carries_no_redstone_level() {
        let view = WorldLongView {
            day_time: 6000,
            game_time: 1_234_567,
        };
        assert_eq!(world_long_reading(WorldAspect::Time, view), Some(6000));
        assert_eq!(
            world_long_reading(WorldAspect::TotalTime, view),
            Some(1_234_567)
        );
        // A channel aspect has no long reading.
        assert_eq!(world_long_reading(WorldAspect::Light, view), None);
        // A long has no redstone level: upstream's writer value aspects are
        // boolean and integer only, so the channel contribution is 0 while the
        // store keeps the exact value.
        let rainy_night = WorldView {
            light: 9,
            raining: true,
            thundering: false,
            day: false,
            day_time: 18_000,
        };
        assert_eq!(world_reading(WorldAspect::Time, rainy_night), 0);
        assert_eq!(world_reading(WorldAspect::TotalTime, rainy_night), 0);
    }

    #[test]
    fn an_integer_world_aspect_reads_the_day_time_modulo_the_day() {
        // Upstream's own game test sets the day time to `1000 + 10 *
        // MINECRAFT_DAY` and reads 1000 (`GameTestsAspectsReadWorld`): the
        // aspect is the day time modulo the Minecraft day, not the raw clock.
        let noon = WorldView {
            light: 0,
            raining: false,
            thundering: false,
            day: true,
            day_time: 6000,
        };
        let exact = world_integer_reading(WorldAspect::DayTime, noon);
        assert_eq!(exact, Some(6000));
        let wrapped = WorldView {
            day_time: 1000 + 10 * MINECRAFT_DAY,
            ..noon
        };
        let wrapped_exact = world_integer_reading(WorldAspect::DayTime, wrapped);
        assert_eq!(wrapped_exact, Some(1000));
        // Java's remainder keeps the dividend's sign; the channel clamps to 0.
        let negative = WorldView {
            day_time: -1,
            ..noon
        };
        let negative_exact = world_integer_reading(WorldAspect::DayTime, negative);
        assert_eq!(negative_exact, Some(-1));
        assert_eq!(world_reading(WorldAspect::DayTime, negative), 0);
        // The integer's clamp is the channel reading (1000 -> 15, 5 -> 5).
        assert_eq!(world_reading(WorldAspect::DayTime, wrapped), 15);
        let five = WorldView {
            day_time: 5,
            ..noon
        };
        assert_eq!(world_reading(WorldAspect::DayTime, five), 5);
        // A long aspect has no integer reading.
        assert_eq!(world_integer_reading(WorldAspect::Time, noon), None);
    }

    #[test]
    fn a_world_reading_is_the_aspects_redstone_level() {
        let rainy_night = WorldView {
            light: 9,
            raining: true,
            thundering: false,
            day: false,
            day_time: 18_000,
        };
        assert_eq!(world_reading(WorldAspect::Light, rainy_night), 9);
        assert_eq!(world_reading(WorldAspect::WeatherRaining, rainy_night), 15);
        assert_eq!(world_reading(WorldAspect::WeatherClear, rainy_night), 0);
        assert_eq!(world_reading(WorldAspect::WeatherThunder, rainy_night), 0);
        assert_eq!(world_reading(WorldAspect::IsDay, rainy_night), 0);
        assert_eq!(world_reading(WorldAspect::IsNight, rainy_night), 15);

        let clear_day = WorldView {
            light: 15,
            raining: false,
            thundering: false,
            day: true,
            day_time: 6000,
        };
        assert_eq!(world_reading(WorldAspect::WeatherClear, clear_day), 15);
        assert_eq!(world_reading(WorldAspect::WeatherRaining, clear_day), 0);
        assert_eq!(world_reading(WorldAspect::IsDay, clear_day), 15);
        assert_eq!(world_reading(WorldAspect::IsNight, clear_day), 0);

        // A storm is its own reading; vanilla sets rain with it, and the aspects
        // report each property independently as upstream's `isRaining`/`isThundering` do.
        let storm = WorldView {
            light: 0,
            raining: true,
            thundering: true,
            day: true,
            day_time: 6000,
        };
        assert_eq!(world_reading(WorldAspect::WeatherThunder, storm), 15);
        // A stored light above 15 (impossible from the level query) still clamps.
        assert_eq!(
            world_reading(
                WorldAspect::Light,
                WorldView {
                    light: 20,
                    ..clear_day
                }
            ),
            15
        );
    }

    #[test]
    fn faces_are_the_engine_direction_order() {
        assert_eq!(FACE_NAMES, ["down", "up", "north", "south", "west", "east"]);
        assert_eq!(face_normal(0), [0, -1, 0]);
        assert_eq!(face_normal(1), [0, 1, 0]);
        assert_eq!(face_normal(2), [0, 0, -1]);
        assert_eq!(face_normal(3), [0, 0, 1]);
        assert_eq!(face_normal(4), [-1, 0, 0]);
        assert_eq!(face_normal(5), [1, 0, 0]);
        for face in 0..FACE_COUNT {
            assert_eq!(face_of_normal(face_normal(face)), Some(face));
        }
        assert_eq!(face_of_normal([0, 0, 0]), None);
    }

    #[test]
    fn a_part_is_placed_on_one_face_only() {
        let parts = PartSlots::new().with(5, Part::Reader).with(3, Part::Writer);
        assert_eq!(parts.get(5), Some(Part::Reader));
        assert_eq!(parts.get(3), Some(Part::Writer));
        assert_eq!(parts.get(0), Some(Part::None));
        // Replacing a face keeps the others.
        let replaced = parts.with(5, Part::None);
        assert_eq!(replaced.get(5), Some(Part::None));
        assert_eq!(replaced.get(3), Some(Part::Writer));
        // Out-of-range faces do nothing.
        assert_eq!(parts.with(9, Part::Writer), parts);
    }

    #[test]
    fn writer_faces_are_listed_in_face_order() {
        let parts = PartSlots::new()
            .with(5, Part::Writer)
            .with(1, Part::Reader)
            .with(2, Part::Writer);
        assert_eq!(parts.reader_faces().collect::<Vec<_>>(), vec![1]);
        assert!(parts.has_writer());
        assert!(!PartSlots::new().with(2, Part::Reader).has_writer());
        // The world readers are listed on their own: the redstone read path must not
        // sample a world reader's face, and the world path must find only its own.
        let mixed = PartSlots::new()
            .with(0, Part::WorldReader)
            .with(3, Part::Reader)
            .with(4, Part::WorldReader);
        assert_eq!(mixed.world_reader_faces().collect::<Vec<_>>(), vec![0, 4]);
        assert_eq!(mixed.reader_faces().collect::<Vec<_>>(), vec![3]);
        assert!(mixed.has_part());
        assert!(PartSlots::new().with(0, Part::WorldReader).has_part());
    }

    #[test]
    fn a_writer_emits_the_channel_on_its_own_face_only() {
        let parts = PartSlots::new().with(3, Part::Writer).with(4, Part::Reader);
        assert_eq!(signal_for_face(parts, 7, 3, false), 7);
        // A reader face gives nothing.
        assert_eq!(signal_for_face(parts, 7, 4, false), 0);
        // An empty face gives nothing.
        assert_eq!(signal_for_face(parts, 7, 0, false), 0);
        // A strong (direct) answer is not carried in this slice.
        assert_eq!(signal_for_face(parts, 7, 3, true), 0);
        // Values are clamped to a redstone level.
        assert_eq!(signal_for_face(parts, 99, 3, false), 15);
        assert_eq!(signal_for_face(parts, 0, 3, false), 0);
    }

    #[test]
    fn only_a_cable_with_a_writer_is_a_signal_source() {
        assert!(is_signal_source(PartSlots::new().with(0, Part::Writer)));
        assert!(!is_signal_source(PartSlots::new().with(0, Part::Reader)));
        assert!(!is_signal_source(PartSlots::new()));
    }

    #[test]
    fn the_channel_takes_the_strongest_reader_level() {
        assert_eq!(channel_value(&[]), 0);
        assert_eq!(channel_value(&[0, 0, 0]), 0);
        assert_eq!(channel_value(&[3, 11, 7]), 11);
        assert_eq!(channel_value(&[15, 2]), 15);
        // Out-of-range readings are clamped to a redstone level.
        assert_eq!(channel_value(&[-4, 99]), 15);
    }

    #[test]
    fn the_status_follows_the_writer_and_its_value() {
        let writer = PartSlots::new().with(2, Part::Writer);
        assert_eq!(status_for(writer, 0), Status::Inactive);
        assert_eq!(status_for(writer, 1), Status::Active);
        // A reader-only cable is active while it reads a value.
        let reader = PartSlots::new().with(2, Part::Reader);
        assert_eq!(status_for(reader, 12), Status::Active);
        assert_eq!(status_for(reader, 0), Status::Inactive);
        // A cable with no part is never active.
        assert_eq!(status_for(PartSlots::new(), 12), Status::Inactive);
    }

    #[test]
    fn the_network_is_the_connected_cable_set() {
        // A line of cables x = 0..=2, with a hole at x = 3.
        let cables = |pos: Pos| pos[1] == 0 && pos[2] == 0 && (0..=2).contains(&pos[0]);
        let mut network = collect_network([0, 0, 0], cables, 64);
        network.sort();
        assert_eq!(network, vec![[0, 0, 0], [1, 0, 0], [2, 0, 0]]);
        // A cable that is not connected in is not reached.
        assert!(
            !collect_network([0, 0, 0], cables, 64).contains(&[5, 0, 0]),
            "a disconnected cable must not join the network"
        );
    }

    #[test]
    fn the_network_is_bounded_against_a_runaway_loop() {
        // An infinite plane of cables: the safety cap stops the walk.
        let plane = |_pos: Pos| true;
        assert_eq!(collect_network([0, 0, 0], plane, 25).len(), 25);
    }

    #[test]
    fn a_sparse_line_keeps_its_whole_cable_budget() {
        // A long cable running east, in empty space: every cable has five
        // neighbours that are not cables. The cap counts cables, so all of them
        // join up to the limit — counting probed positions instead cut the line
        // off at about a fifth of it.
        let line = |pos: Pos| pos[1] == 0 && pos[2] == 0 && (0..600).contains(&pos[0]);
        let network = collect_network([0, 0, 0], line, 512);
        assert_eq!(
            network.len(),
            512,
            "512 cables in a row are all in the network"
        );
        assert!(network.contains(&[511, 0, 0]), "and the far end is reached");
    }

    #[test]
    fn a_block_that_is_not_a_cable_starts_no_network() {
        assert!(collect_network([0, 0, 0], |_pos| false, 64).is_empty());
        assert!(collect_network([0, 0, 0], |_pos| true, 0).is_empty());
    }

    #[test]
    fn a_typed_integer_keeps_its_exact_value() {
        let value = TypedValue::parse("integer", "42").expect("an integer typed value parses");
        assert_eq!(value, TypedValue::Integer(42));
        assert_eq!(value.exact_string(), "integer:42");
        assert_eq!(value.type_name(), "integer");
        // A negative integer is stored exact; only its redstone level clamps.
        let negative = TypedValue::parse("integer", "-5").expect("a negative integer parses");
        assert_eq!(negative.exact_string(), "integer:-5");
        assert_eq!(negative.redstone_level(), 0);
    }

    #[test]
    fn a_typed_boolean_keeps_its_exact_value() {
        let on = TypedValue::parse("boolean", "true").expect("a boolean typed value parses");
        assert_eq!(on, TypedValue::Boolean(true));
        assert_eq!(on.exact_string(), "boolean:true");
        assert_eq!(on.redstone_level(), 15);
        let off = TypedValue::parse("boolean", "false").expect("a boolean typed value parses");
        assert_eq!(off.exact_string(), "boolean:false");
        assert_eq!(off.redstone_level(), 0);
    }

    #[test]
    fn a_typed_value_reads_as_its_redstone_level() {
        assert_eq!(TypedValue::Integer(7).redstone_level(), 7);
        assert_eq!(TypedValue::Integer(15).redstone_level(), 15);
        assert_eq!(TypedValue::Integer(42).redstone_level(), 15);
        assert_eq!(TypedValue::Integer(0).redstone_level(), 0);
    }

    #[test]
    fn a_typed_long_keeps_its_exact_value_beyond_i32() {
        // Upstream `long` is a Java long (ValueTypeLong: Long.parseLong, LongTag),
        // distinct from `integer` (Java int). 3000000000 does not fit an i32.
        let value = TypedValue::parse("long", "3000000000").expect("a long typed value parses");
        assert_eq!(value, TypedValue::Long(3_000_000_000));
        assert_eq!(value.exact_string(), "long:3000000000");
        assert_eq!(value.type_name(), "long");
        // Distinctness: a long 42 is not an integer 42.
        assert_ne!(TypedValue::Long(42), TypedValue::Integer(42));
        // A negative long is stored exact; only its redstone level clamps.
        let negative = TypedValue::parse("long", "-3000000000").expect("a negative long parses");
        assert_eq!(negative.exact_string(), "long:-3000000000");
        assert_eq!(negative.redstone_level(), 0);
        // The full signed 64-bit range round-trips exact.
        assert_eq!(
            TypedValue::parse("long", "9223372036854775807"),
            Some(TypedValue::Long(i64::MAX))
        );
        assert_eq!(
            TypedValue::parse("long", "-9223372036854775808"),
            Some(TypedValue::Long(i64::MIN))
        );
    }

    #[test]
    fn a_typed_long_reads_as_its_redstone_level() {
        assert_eq!(TypedValue::Long(7).redstone_level(), 7);
        assert_eq!(TypedValue::Long(3_000_000_000).redstone_level(), 15);
        assert_eq!(TypedValue::Long(i64::MAX).redstone_level(), 15);
        assert_eq!(TypedValue::Long(0).redstone_level(), 0);
        assert_eq!(TypedValue::Long(i64::MIN).redstone_level(), 0);
    }

    #[test]
    fn an_unported_typed_value_type_is_refused() {
        assert_eq!(TypedValue::parse("integer", "seven"), None);
        assert_eq!(TypedValue::parse("boolean", "yes"), None);
        // Overflow beyond the Java long range and non-numeric text are refused,
        // as upstream's Long.parseLong throws NumberFormatException.
        assert_eq!(TypedValue::parse("long", "9223372036854775808"), None);
        assert_eq!(TypedValue::parse("long", "-9223372036854775809"), None);
        assert_eq!(TypedValue::parse("long", "seven"), None);
        // `double` is carried since slice 29; `nbt` is a remaining refused family.
        assert_eq!(TypedValue::parse("nbt", "{a:1}"), None);
    }

    #[test]
    fn a_typed_string_keeps_its_exact_value() {
        // Upstream ValueTypeString: any text parses unchanged, is stored as a
        // StringTag and compares by its text. A string has no redstone level.
        let value = TypedValue::parse("string", "hello").expect("a string typed value parses");
        assert_eq!(value, TypedValue::String("hello".into()));
        assert_eq!(value.exact_string(), "string:hello");
        assert_eq!(value.type_name(), "string");
        // digits are text, not the integer they spell
        let digits = TypedValue::parse("string", "42").expect("digits parse as a string");
        assert_eq!(digits, TypedValue::String("42".into()));
        assert_ne!(digits, TypedValue::Integer(42));
        assert_eq!(digits.exact_string(), "string:42");
        // the empty string is a value (upstream's default)
        let empty = TypedValue::parse("string", "").expect("the empty string parses");
        assert_eq!(empty.exact_string(), "string:");
    }

    #[test]
    fn a_typed_string_reads_as_its_redstone_level() {
        // Upstream has no string-to-redstone writer aspect, so a string
        // contributes nothing to the channel.
        assert_eq!(TypedValue::String("hello".into()).redstone_level(), 0);
        assert_eq!(TypedValue::String("15".into()).redstone_level(), 0);
        assert_eq!(TypedValue::String(String::new()).redstone_level(), 0);
    }

    #[test]
    fn a_typed_list_keeps_its_exact_elements() {
        // Upstream ValueTypeList: one element value type per list and no
        // redstone conversion. The carried subset is a homogeneous list of
        // carried scalars.
        let numbers = TypedValue::parse("list", "1,2,3").expect("an integer list parses");
        assert_eq!(
            numbers,
            TypedValue::List(vec![
                TypedValue::Integer(1),
                TypedValue::Integer(2),
                TypedValue::Integer(3)
            ])
        );
        assert_eq!(numbers.exact_string(), "list:[1, 2, 3]");
        assert_eq!(numbers.type_name(), "list");
        // A list is not the scalar its first element names.
        assert_ne!(
            TypedValue::parse("list", "1"),
            TypedValue::parse("integer", "1")
        );
        // Elements keep their own type and exact text.
        let text = TypedValue::parse("list", "a,b").expect("a string list parses");
        assert_eq!(text.exact_string(), "list:[a, b]");
        let flags = TypedValue::parse("list", "true,false").expect("a boolean list parses");
        assert_eq!(flags.exact_string(), "list:[true, false]");
        // The empty list is a value.
        let empty = TypedValue::parse("list", "").expect("the empty list parses");
        assert_eq!(empty.exact_string(), "list:[]");
    }

    #[test]
    fn a_typed_list_needs_one_element_type() {
        // Upstream's list has exactly one element value type: a mixed list is
        // refused, and so is an element that does not read as the first type.
        assert_eq!(TypedValue::parse("list", "1,two"), None);
        assert_eq!(TypedValue::parse("list", "1,true"), None);
        // An empty element is not a value.
        assert_eq!(TypedValue::parse("list", "1,,3"), None);
        // `[2]` is not a nested list element: it reads as text, so the list is mixed.
        assert_eq!(TypedValue::parse("list", "1,[2]"), None);
    }

    #[test]
    fn a_typed_list_reads_as_its_redstone_level() {
        // No list-to-redstone writer aspect upstream: a list contributes 0.
        let value = TypedValue::parse("list", "1,2,3").expect("a list parses");
        assert_eq!(value.redstone_level(), 0);
        // No operator applies to a list yet.
        assert_eq!(apply_operator("increment", &value), None);
    }

    #[test]
    fn a_typed_double_keeps_its_exact_value() {
        // Upstream ValueTypeDouble: `Double.parseDouble` text, a `DoubleTag`
        // payload and `Double.toString` display. The port keeps the IEEE bits
        // (the pin's own `Tag::Double(u64)` shape), so equality is exact.
        let value = TypedValue::parse("double", "1.5").expect("a double typed value parses");
        assert_eq!(value, TypedValue::Double(1.5f64.to_bits()));
        assert_eq!(value.exact_string(), "double:1.5");
        assert_eq!(value.type_name(), "double");
        // A double is not the integer that spells the same digits.
        assert_ne!(
            TypedValue::parse("double", "2"),
            TypedValue::parse("integer", "2")
        );
        // Rust's f64 Display spells an integral double `2`, Java's `2.0`
        // (recorded deviation).
        assert_eq!(
            TypedValue::parse("double", "2")
                .expect("an integral double parses")
                .exact_string(),
            "double:2"
        );
        // Negative and fractional values stay exact.
        assert_eq!(
            TypedValue::parse("double", "-2.25")
                .expect("a negative double parses")
                .exact_string(),
            "double:-2.25"
        );
        // Negative zero normalizes to zero, as the pin's NBT load does
        // (recorded deviation from Java's `-0.0` display).
        assert_eq!(
            TypedValue::parse("double", "-0.0"),
            TypedValue::parse("double", "0.0")
        );
        // Java accepts NaN; so does this.
        assert_eq!(
            TypedValue::parse("double", "NaN")
                .expect("NaN parses")
                .exact_string(),
            "double:NaN"
        );
        // Non-numeric text is refused, as Double.parseDouble throws.
        assert_eq!(TypedValue::parse("double", "one"), None);
    }

    #[test]
    fn a_typed_double_carries_no_redstone_level() {
        // The Redstone Writer has boolean and integer value aspects only
        // (AspectWriteBuilders.java:263-265), so a double adds nothing to the
        // channel.
        for raw in ["1.5", "15", "-2.25", "NaN"] {
            let value = TypedValue::parse("double", raw).expect("a double parses");
            assert_eq!(value.redstone_level(), 0, "raw {raw}");
        }
    }

    #[test]
    fn a_double_steps_by_one_under_the_number_operators() {
        // ValueTypeDouble.increment/decrement (:110-116).
        let value = TypedValue::parse("double", "1.5").expect("a double parses");
        assert_eq!(
            apply_operator("increment", &value),
            TypedValue::parse("double", "2.5")
        );
        assert_eq!(
            apply_operator("decrement", &value),
            TypedValue::parse("double", "0.5")
        );
        assert_eq!(apply_operator("not", &value), None);
    }

    #[test]
    fn an_inventory_reader_is_a_known_part() {
        // Upstream's `PartTypeInventoryReader` is placed like any other part item; the cable's
        // state table must name it, or `/setblock` and the item click cannot place one.
        assert!(
            Part::from_name("inventory_reader").is_some(),
            "the cable's state must accept an inventory reader"
        );
        assert_eq!(
            Part::from_name("inventory_reader").map(Part::name),
            Some("inventory_reader")
        );
    }

    #[test]
    fn an_inventory_reader_keeps_its_cable_active_and_lists_its_face() {
        // `status_for` counts any carried part; an inventory reader is a part too, and the
        // recompute must find only its own faces (never sampling them as redstone/world).
        let parts = PartSlots::new()
            .with(2, Part::InventoryReader)
            .with(3, Part::Reader)
            .with(5, Part::InventoryReader);
        assert_eq!(
            status_for(PartSlots::new().with(2, Part::InventoryReader), 12),
            Status::Active,
            "a cable carrying only an inventory reader still has a part"
        );
        assert_eq!(
            parts.inventory_reader_faces().collect::<Vec<_>>(),
            vec![2, 5]
        );
        assert_eq!(parts.reader_faces().collect::<Vec<_>>(), vec![3]);
        assert!(parts.has_part());
    }

    #[test]
    fn the_count_aspect_round_trips_its_name() {
        // Slice 5 carries upstream's INTEGER_COUNT (`Aspects.Read.Inventory`, the summed
        // stack counts); slice 13 adds the remaining integer, boolean and double
        // aspects. The list/object aspects do not parse here.
        assert_eq!(
            InventoryAspect::ALL,
            [
                InventoryAspect::Count,
                InventoryAspect::Slots,
                InventoryAspect::SlotsFilled,
                InventoryAspect::Full,
                InventoryAspect::Empty,
                InventoryAspect::NonEmpty,
                InventoryAspect::Applicable,
                InventoryAspect::FillRatio,
            ]
        );
        assert_eq!(
            InventoryAspect::from_name("count"),
            Some(InventoryAspect::Count)
        );
        assert_eq!(InventoryAspect::Count.name(), "count");
        assert_eq!(
            InventoryAspect::from_name("slots"),
            Some(InventoryAspect::Slots)
        );
        assert_eq!(
            InventoryAspect::from_name("slotsfilled"),
            Some(InventoryAspect::SlotsFilled)
        );
        assert_eq!(
            InventoryAspect::from_name("full"),
            Some(InventoryAspect::Full)
        );
        assert_eq!(
            InventoryAspect::from_name("empty"),
            Some(InventoryAspect::Empty)
        );
        assert_eq!(
            InventoryAspect::from_name("nonempty"),
            Some(InventoryAspect::NonEmpty)
        );
        assert_eq!(
            InventoryAspect::from_name("applicable"),
            Some(InventoryAspect::Applicable)
        );
        assert_eq!(
            InventoryAspect::from_name("fillratio"),
            Some(InventoryAspect::FillRatio)
        );
        assert_eq!(InventoryAspect::from_name("itemstacks"), None);
        assert_eq!(InventoryAspect::from_name("none"), None);
    }

    #[test]
    fn the_inventory_aspects_read_slots_filled_and_booleans_per_slot() {
        // Upstream's remaining inventory aspects (Aspects.java:398-481) over
        // the per-slot counts the pin handler answers (0 for an empty slot).
        let empty27 = [0u32; 27];
        let seven = {
            let mut slots = [0u32; 27];
            slots[0] = 7;
            slots
        };
        let absent: [u32; 0] = [];
        assert_eq!(inventory_reading(InventoryAspect::Slots, &empty27), 27);
        assert_eq!(inventory_reading(InventoryAspect::Slots, &absent), 0);
        assert_eq!(inventory_reading(InventoryAspect::SlotsFilled, &empty27), 0);
        assert_eq!(inventory_reading(InventoryAspect::SlotsFilled, &seven), 1);
        assert_eq!(
            inventory_reading(InventoryAspect::SlotsFilled, &[1, 0, 64]),
            2
        );
        // Booleans read 15/0; full is vacuously true on an absent handler,
        // exactly upstream's null-inventory reading.
        assert_eq!(inventory_reading(InventoryAspect::Empty, &empty27), 15);
        assert_eq!(inventory_reading(InventoryAspect::Empty, &absent), 15);
        assert_eq!(inventory_reading(InventoryAspect::Empty, &seven), 0);
        assert_eq!(inventory_reading(InventoryAspect::NonEmpty, &seven), 15);
        assert_eq!(inventory_reading(InventoryAspect::NonEmpty, &empty27), 0);
        assert_eq!(inventory_reading(InventoryAspect::Full, &empty27), 0);
        assert_eq!(inventory_reading(InventoryAspect::Full, &absent), 15);
        assert_eq!(inventory_reading(InventoryAspect::Full, &[1, 64, 1]), 15);
        assert_eq!(inventory_reading(InventoryAspect::Applicable, &empty27), 15);
        assert_eq!(inventory_reading(InventoryAspect::Applicable, &absent), 0);
        // FillRatio channel clamp is round(filled/slots * 15).
        assert_eq!(inventory_reading(InventoryAspect::FillRatio, &seven), 1);
        assert_eq!(inventory_reading(InventoryAspect::FillRatio, &empty27), 0);
        assert_eq!(inventory_reading(InventoryAspect::FillRatio, &absent), 0);
        assert_eq!(inventory_reading(InventoryAspect::FillRatio, &[1, 1]), 15);
    }

    #[test]
    fn a_fluid_reader_is_a_known_part() {
        // Upstream's `PartTypeFluidReader` is placed like any other part item; the cable's
        // state table must name it, or `/setblock` and the item click cannot place one.
        assert!(
            Part::from_name("fluid_reader").is_some(),
            "the cable's state must accept a fluid reader"
        );
        assert_eq!(
            Part::from_name("fluid_reader").map(Part::name),
            Some("fluid_reader")
        );
    }

    #[test]
    fn a_fluid_reader_keeps_its_cable_active_and_lists_its_face() {
        // `status_for` counts any carried part; a fluid reader is a part too, and the
        // recompute must find only its own faces (never sampling them as redstone/world).
        let parts = PartSlots::new()
            .with(2, Part::FluidReader)
            .with(3, Part::Reader)
            .with(5, Part::FluidReader);
        assert_eq!(
            status_for(PartSlots::new().with(2, Part::FluidReader), 12),
            Status::Active,
            "a cable carrying only a fluid reader still has a part"
        );
        assert_eq!(parts.fluid_reader_faces().collect::<Vec<_>>(), vec![2, 5]);
        assert_eq!(parts.reader_faces().collect::<Vec<_>>(), vec![3]);
        assert!(parts.has_part());
    }

    #[test]
    fn the_amount_aspect_round_trips_its_name() {
        // Slice 6 carries upstream's INTEGER_AMOUNT (`Aspects.Read.Fluid`, the activatable
        // tank-0 amount, default tankid 0); slice 12 adds the remaining integer,
        // boolean and double aspects. The list/object aspects do not parse here.
        assert_eq!(
            FluidAspect::ALL,
            [
                FluidAspect::Amount,
                FluidAspect::TotalAmount,
                FluidAspect::Capacity,
                FluidAspect::TotalCapacity,
                FluidAspect::Tanks,
                FluidAspect::Full,
                FluidAspect::Empty,
                FluidAspect::NonEmpty,
                FluidAspect::Applicable,
                FluidAspect::FillRatio,
            ]
        );
        assert_eq!(FluidAspect::from_name("amount"), Some(FluidAspect::Amount));
        assert_eq!(FluidAspect::Amount.name(), "amount");
        assert_eq!(
            FluidAspect::from_name("totalamount"),
            Some(FluidAspect::TotalAmount)
        );
        assert_eq!(
            FluidAspect::from_name("capacity"),
            Some(FluidAspect::Capacity)
        );
        assert_eq!(
            FluidAspect::from_name("totalcapacity"),
            Some(FluidAspect::TotalCapacity)
        );
        assert_eq!(FluidAspect::from_name("tanks"), Some(FluidAspect::Tanks));
        assert_eq!(FluidAspect::from_name("full"), Some(FluidAspect::Full));
        assert_eq!(FluidAspect::from_name("empty"), Some(FluidAspect::Empty));
        assert_eq!(
            FluidAspect::from_name("nonempty"),
            Some(FluidAspect::NonEmpty)
        );
        assert_eq!(
            FluidAspect::from_name("applicable"),
            Some(FluidAspect::Applicable)
        );
        assert_eq!(
            FluidAspect::from_name("fillratio"),
            Some(FluidAspect::FillRatio)
        );
        assert_eq!(FluidAspect::from_name("fluidstacks"), None);
        assert_eq!(FluidAspect::from_name("capacities"), None);
        assert_eq!(FluidAspect::from_name("fluid"), None);
        assert_eq!(FluidAspect::from_name("none"), None);
    }

    #[test]
    fn a_fluid_amount_is_exact_and_clamps_to_the_channel() {
        // Upstream's amount aspect reads the (default tank 0) tank's amount, 0 for an empty
        // or absent tank; the exact millibuckets stay the readout, and only the redstone
        // level a cable network/work writer sees clamps to 0..15.
        assert_eq!(fluid_reading(FluidAspect::Amount, &[]), 0);
        assert_eq!(fluid_reading(FluidAspect::Amount, &[(0, 0)]), 0);
        assert_eq!(fluid_reading(FluidAspect::Amount, &[(7, 1000)]), 7);
        assert_eq!(
            fluid_reading(FluidAspect::Amount, &[(333, 1000), (1000, 1000)]),
            333
        );
        assert_eq!(fluid_redstone_level(0), 0);
        assert_eq!(fluid_redstone_level(7), 7);
        assert_eq!(fluid_redstone_level(15), 15);
        assert_eq!(fluid_redstone_level(333), 15);
        assert_eq!(fluid_redstone_level(1000), 15);
        assert_eq!(fluid_redstone_level(u64::MAX), 15);
    }

    #[test]
    fn the_fluid_aspects_read_amounts_capacities_and_booleans_per_tank() {
        // Upstream's remaining fluid aspects (Aspects.java:284-370) over the
        // (amount, capacity) pairs the pin handler answers per tank.
        let level1 = [(333, 1000)];
        let full = [(1000, 1000)];
        let empty = [(0, 0)];
        let absent: [(u32, u32); 0] = [];
        assert_eq!(fluid_reading(FluidAspect::TotalAmount, &level1), 333);
        assert_eq!(
            fluid_reading(FluidAspect::TotalAmount, &[(333, 1000), (1000, 1000)]),
            1333
        );
        assert_eq!(
            fluid_reading(FluidAspect::TotalAmount, &[(u32::MAX, 0), (1, 0)]),
            u64::from(i32::MAX as u32)
        );
        assert_eq!(fluid_reading(FluidAspect::Capacity, &level1), 1000);
        assert_eq!(fluid_reading(FluidAspect::Capacity, &empty), 0);
        assert_eq!(
            fluid_reading(FluidAspect::TotalCapacity, &[(333, 1000), (1, 500)]),
            1500
        );
        assert_eq!(fluid_reading(FluidAspect::Tanks, &level1), 1);
        assert_eq!(fluid_reading(FluidAspect::Tanks, &absent), 0);
        // Booleans read 15/0: full needs capacity > 0 and amount == capacity.
        assert_eq!(fluid_reading(FluidAspect::Full, &full), 15);
        assert_eq!(fluid_reading(FluidAspect::Full, &level1), 0);
        assert_eq!(fluid_reading(FluidAspect::Full, &empty), 0);
        assert_eq!(fluid_reading(FluidAspect::Full, &absent), 0);
        assert_eq!(fluid_reading(FluidAspect::Empty, &empty), 15);
        assert_eq!(fluid_reading(FluidAspect::Empty, &absent), 15);
        assert_eq!(fluid_reading(FluidAspect::Empty, &level1), 0);
        assert_eq!(fluid_reading(FluidAspect::NonEmpty, &level1), 15);
        assert_eq!(fluid_reading(FluidAspect::NonEmpty, &empty), 0);
        assert_eq!(fluid_reading(FluidAspect::Applicable, &level1), 15);
        assert_eq!(fluid_reading(FluidAspect::Applicable, &absent), 0);
        // FillRatio channel clamp is round(ratio * 15) of tank 0's pair.
        assert_eq!(fluid_reading(FluidAspect::FillRatio, &level1), 5);
        assert_eq!(fluid_reading(FluidAspect::FillRatio, &full), 15);
        assert_eq!(fluid_reading(FluidAspect::FillRatio, &empty), 0);
        assert_eq!(fluid_reading(FluidAspect::FillRatio, &absent), 0);
    }

    #[test]
    fn the_crystalized_menril_cycle_conserves_chunks() {
        // Upstream's crafting cycle (slice 14 gate): nine crystalized menril
        // chunks craft one crystalized menril block, and the block breaks
        // back into nine chunks (crafting_shaped CCC/CCC/CCC and its
        // shapeless inverse) - the cycle conserves chunks exactly.
        assert_eq!(MENRIL_CHUNKS_PER_BLOCK, 9);
        assert_eq!(
            CRYSTALIZED_MENRIL_BLOCK_ID,
            "integrateddynamics:crystalized_menril_block"
        );
        let chunks_per_block = |blocks: u32| blocks * MENRIL_CHUNKS_PER_BLOCK;
        assert_eq!(chunks_per_block(1), 9);
        assert_eq!(chunks_per_block(2), 18);
        assert_eq!(chunks_per_block(0), 0);
    }

    #[test]
    fn a_squeezer_yields_one_bucket_of_resin_per_log_into_an_empty_tank() {
        // Upstream (BlockEntitySqueezer.java:74, recipe/squeezer/base/
        // menril_resin_logs.json): the tank holds one bucket (1000 mB) and
        // one menril log yields exactly 1000 mB of menril resin; the ticker
        // squeezes only into an empty tank.
        assert_eq!(SQUEEZER_TANK_CAPACITY_MB, 1000);
        assert_eq!(RESIN_PER_MENRIL_LOG_MB, 1000);
        assert_eq!(MENRIL_RESIN_ID, "integrateddynamics:menril_resin");
        // Restored amounts clamp to the declared ranges.
        assert_eq!(SqueezerTank::load(-5).resin_mb(), 0);
        assert_eq!(SqueezerTank::load(1500).resin_mb(), 1000);
        assert_eq!(SqueezerTank::load(250).resin_mb(), 250);
        // One log into an empty tank fills it exactly; a second squeeze is
        // refused and changes nothing.
        let mut tank = SqueezerTank::load(0);
        assert!(tank.squeeze_one_log());
        assert_eq!(tank.resin_mb(), 1000);
        assert!(!tank.squeeze_one_log());
        assert_eq!(tank.resin_mb(), 1000);
        // A partly filled tank squeezes nothing either.
        let mut partial = SqueezerTank::load(250);
        assert!(!partial.squeeze_one_log());
        assert_eq!(partial.resin_mb(), 250);
    }

    #[test]
    fn a_chorus_squeeze_yields_125_mb_in_an_empty_tank_and_refuses_a_second() {
        // Upstream (recipe/squeezer/base/liquid_chorus.json and
        // liquid_chorus_proto.json): one popped chorus fruit or one proto
        // chorus yields exactly 125 mB of liquid chorus into an empty tank;
        // the menril log still yields its 1000 mB of menril resin.
        assert_eq!(LIQUID_CHORUS_ID, "integrateddynamics:liquid_chorus");
        assert_eq!(CHORUS_MB_PER_SQUEEZE, 125);
        assert_eq!(
            squeeze_recipe(POPPED_CHORUS_FRUIT_ID),
            Some(SqueezeRecipe {
                fluid: ProcessFluid::LiquidChorus,
                amount_mb: CHORUS_MB_PER_SQUEEZE,
            })
        );
        assert_eq!(
            squeeze_recipe(PROTO_CHORUS_ID),
            Some(SqueezeRecipe {
                fluid: ProcessFluid::LiquidChorus,
                amount_mb: CHORUS_MB_PER_SQUEEZE,
            })
        );
        assert_eq!(
            squeeze_recipe("integrateddynamics:menril_log").map(|r| (r.fluid, r.amount_mb)),
            Some((ProcessFluid::MenrilResin, RESIN_PER_MENRIL_LOG_MB))
        );
        // A squeezed popped chorus fruit fills an empty tank exactly and a
        // second squeeze into the now-nonempty tank is refused unchanged.
        let mut tank = SqueezerTank::default();
        assert!(tank.squeeze_item(POPPED_CHORUS_FRUIT_ID));
        assert_eq!(tank.fluid(), ProcessFluid::LiquidChorus);
        assert_eq!(tank.fluid().id(), LIQUID_CHORUS_ID);
        assert_eq!(tank.amount_mb(), 125);
        assert!(!tank.squeeze_item(POPPED_CHORUS_FRUIT_ID));
        assert_eq!(tank.fluid(), ProcessFluid::LiquidChorus);
        assert_eq!(tank.amount_mb(), 125);
        // A proto chorus gives the same fluid and amount.
        let mut proto = SqueezerTank::default();
        assert!(proto.squeeze_item(PROTO_CHORUS_ID));
        assert_eq!(proto.fluid(), ProcessFluid::LiquidChorus);
        assert_eq!(proto.amount_mb(), 125);
    }

    #[test]
    fn a_chorus_basin_dries_over_300_ticks_into_one_crystalized_chorus_block() {
        // Upstream (recipe/drying_basin/base/crystalized_chorus_block.json):
        // 1000 mB of liquid chorus dries over exactly 300 ticks into one
        // crystalized chorus block; the menril resin basin stays 150 ticks.
        assert_eq!(
            CRYSTALIZED_CHORUS_BLOCK_ID,
            "integrateddynamics:crystalized_chorus_block"
        );
        assert_eq!(CHORUS_MB_PER_CRYSTALIZED_BLOCK, 1000);
        assert_eq!(CRYSTALIZED_CHORUS_DRY_TICKS, 300);
        let recipe = drying_recipe(ProcessFluid::LiquidChorus)
            .expect("liquid chorus has a carried drying recipe");
        assert_eq!(recipe.input, ProcessFluid::LiquidChorus);
        assert_eq!(recipe.amount_mb, CHORUS_MB_PER_CRYSTALIZED_BLOCK);
        assert_eq!(recipe.ticks, CRYSTALIZED_CHORUS_DRY_TICKS);
        assert_eq!(recipe.output_item, CRYSTALIZED_CHORUS_BLOCK_ID);
        assert_eq!(
            drying_recipe(ProcessFluid::MenrilResin).map(|r| (r.ticks, r.output_item)),
            Some((CRYSTALIZED_DRY_TICKS, CRYSTALIZED_MENRIL_BLOCK_ID))
        );
        let mut basin = DryingBasin::default();
        assert!(basin.fill_fluid(ProcessFluid::LiquidChorus));
        assert_eq!(basin.fluid(), ProcessFluid::LiquidChorus);
        assert_eq!(basin.amount_mb(), 1000);
        assert!(!basin.fill_fluid(ProcessFluid::LiquidChorus));
        for _ in 0..300 {
            basin.tick_one();
        }
        assert_eq!(basin.progress(), 300);
        assert_eq!(basin.amount_mb(), 1000);
        assert_eq!(basin.output(), 0);
        assert_eq!(basin.output_item(), None);
        basin.tick_one();
        assert_eq!(basin.amount_mb(), 0);
        assert_eq!(basin.progress(), 0);
        assert_eq!(basin.output(), 1);
        assert_eq!(basin.output_item(), Some(CRYSTALIZED_CHORUS_BLOCK_ID));
    }

    #[test]
    fn an_underfull_or_mismatched_chorus_tank_never_progresses() {
        let mut thin = DryingBasin::load_fluid(ProcessFluid::LiquidChorus, 999, 40, None);
        thin.tick_one();
        assert_eq!(thin.progress(), 0);
        assert_eq!(thin.amount_mb(), 999);
        let mut mismatched = DryingBasin::load_fluid(ProcessFluid::Empty, 1000, 40, None);
        mismatched.tick_one();
        assert_eq!(mismatched.progress(), 0);
        assert_eq!(mismatched.amount_mb(), 1000);
    }

    #[test]
    fn a_loaded_tank_keeps_its_saved_fluid_identity_and_readouts_name_it() {
        let squeezed = SqueezerTank::load_fluid(ProcessFluid::LiquidChorus, 125);
        assert_eq!(squeezed.fluid(), ProcessFluid::LiquidChorus);
        assert_eq!(squeezed.amount_mb(), 125);
        let saved = DryingBasin::load_fluid(ProcessFluid::LiquidChorus, 1000, 40, None);
        assert_eq!(saved.fluid(), ProcessFluid::LiquidChorus);
        assert_eq!(saved.amount_mb(), 1000);
        assert_eq!(saved.fluid().id(), LIQUID_CHORUS_ID);
        assert_eq!(
            ProcessFluid::from_id("integrateddynamics:liquid_chorus"),
            Some(ProcessFluid::LiquidChorus)
        );
        assert_eq!(
            ProcessFluid::from_id("integrateddynamics:menril_resin"),
            Some(ProcessFluid::MenrilResin)
        );
        assert_eq!(
            ProcessFluid::from_id("minecraft:empty"),
            Some(ProcessFluid::Empty)
        );
        assert_eq!(ProcessFluid::from_id("integrateddynamics:unknown"), None);
        assert_eq!(
            crystalized_output_item("integrateddynamics:crystalized_chorus_block"),
            Some(CRYSTALIZED_CHORUS_BLOCK_ID)
        );
        assert_eq!(
            crystalized_output_item("integrateddynamics:crystalized_menril_block"),
            Some(CRYSTALIZED_MENRIL_BLOCK_ID)
        );
        assert_eq!(crystalized_output_item("minecraft:stone"), None);
    }

    #[test]
    fn a_drying_basin_drains_one_bucket_of_resin_into_one_crystalized_block() {
        // Upstream (recipe/drying_basin/base/crystalized_menril_block.json +
        // BlockEntityDryingBasin ticker): 1000 mB resin dries over 150 ticks
        // into one crystalized menril block; the fluid drains at completion.
        assert_eq!(DRYING_BASIN_TANK_CAPACITY_MB, 1000);
        assert_eq!(CRYSTALIZED_DRY_TICKS, 150);
        assert_eq!(RESIN_MB_PER_CRYSTALIZED_BLOCK, 1000);
        // Restored amounts clamp to the declared ranges.
        let clamped = DryingBasin::load(-5, 999, 9);
        assert_eq!(clamped.resin_mb(), 0);
        assert_eq!(clamped.progress(), 150);
        assert_eq!(clamped.output(), 1);
        // Fill only into an empty tank (the squeeze-into-empty rule carried).
        let mut basin = DryingBasin::load(0, 0, 0);
        assert!(basin.fill_resin());
        assert_eq!(basin.resin_mb(), 1000);
        assert!(!basin.fill_resin());
        // Ticks advance progress only with a full tank and no output yet;
        // at 150 ticks the next tick drains the resin and yields one block.
        for _ in 0..150 {
            basin.tick_one();
        }
        assert_eq!(basin.resin_mb(), 1000);
        assert_eq!(basin.progress(), 150);
        assert_eq!(basin.output(), 0);
        basin.tick_one();
        assert_eq!(basin.resin_mb(), 0);
        assert_eq!(basin.output(), 1);
        assert_eq!(basin.progress(), 0);
        // With the output slot occupied nothing progresses or drains.
        basin.tick_one();
        assert_eq!(basin.output(), 1);
        assert_eq!(basin.resin_mb(), 0);
        // An under-full tank never progresses (insufficient-resin edge).
        let mut thin = DryingBasin::load(999, 40, 0);
        thin.tick_one();
        assert_eq!(thin.progress(), 0);
        assert_eq!(thin.resin_mb(), 999);
        // An empty tank stays empty and idle.
        let mut dry = DryingBasin::load(0, 40, 0);
        dry.tick_one();
        assert_eq!(dry.progress(), 0);
        assert_eq!(dry.output(), 0);
    }

    #[test]
    fn a_transformer_applies_operators_to_typed_values_exactly() {
        // Upstream's unary operators (Operators.java:140-145, :216-228):
        // not negates a boolean; increment/decrement step a number by one,
        // preserving its exact type. Wrong-type and overflow refuse.
        assert_eq!(
            apply_operator("increment", &TypedValue::Integer(7)),
            Some(TypedValue::Integer(8))
        );
        assert_eq!(
            apply_operator("decrement", &TypedValue::Integer(7)),
            Some(TypedValue::Integer(6))
        );
        assert_eq!(
            apply_operator("increment", &TypedValue::Long(3_000_000_000)),
            Some(TypedValue::Long(3_000_000_001))
        );
        assert_eq!(
            apply_operator("increment", &TypedValue::Long(-5)),
            Some(TypedValue::Long(-4))
        );
        assert_eq!(
            apply_operator("not", &TypedValue::Boolean(true)),
            Some(TypedValue::Boolean(false))
        );
        assert_eq!(
            apply_operator("not", &TypedValue::Boolean(false)),
            Some(TypedValue::Boolean(true))
        );
        // Wrong-type differentials refuse (upstream getValue throws).
        assert_eq!(apply_operator("not", &TypedValue::Integer(7)), None);
        assert_eq!(
            apply_operator("increment", &TypedValue::Boolean(true)),
            None
        );
        assert_eq!(
            apply_operator("decrement", &TypedValue::Boolean(false)),
            None
        );
        // Overflow refuses instead of wrapping.
        assert_eq!(
            apply_operator("increment", &TypedValue::Integer(i64::MAX)),
            None
        );
        assert_eq!(
            apply_operator("decrement", &TypedValue::Long(i64::MIN)),
            None
        );
        // Unknown operators refuse.
        assert_eq!(apply_operator("negate", &TypedValue::Integer(7)), None);
        assert_eq!(apply_operator("", &TypedValue::Boolean(true)), None);
        // A string carries none of the unary operators.
        assert_eq!(apply_operator("not", &TypedValue::String("x".into())), None);
        assert_eq!(
            apply_operator("increment", &TypedValue::String("7".into())),
            None
        );
    }

    #[test]
    fn a_mechanical_squeezer_spends_80_fe_a_tick_for_fifteen_ticks_per_log() {
        // Upstream (BlockMechanicalSqueezerConfig: capacity 100000,
        // consumption 80; menril_resin_logs recipe: duration 15, 1000 mB,
        // 2 guaranteed chunks): a charged machine squeezes one log for
        // 15 working ticks at 80 FE each (1200 FE), then emits resin+chunks.
        assert_eq!(MECH_ENERGY_CAPACITY, 100_000);
        assert_eq!(MECH_ENERGY_PER_TICK, 80);
        assert_eq!(MECH_SQUEEZE_TICKS, 15);
        assert_eq!(MECH_SQUEEZER_TANK_CAPACITY_MB, 100_000);
        assert_eq!(GUARANTEED_CHUNKS_PER_MECH_SQUEEZE, 2);
        let mut machine = MechanicalSqueezer::load(MechanicalSqueezerSaved {
            energy: -5,
            ..MechanicalSqueezerSaved::default()
        });
        assert_eq!(machine.energy(), 0);
        assert_eq!(machine.progress(), 0);
        // Charging is room-bound (receiveEnergy semantics).
        assert_eq!(machine.charge(5000), 5000);
        assert_eq!(machine.charge(200_000), 95_000);
        assert_eq!(machine.energy(), 100_000);
        // No input, no work; energy alone does nothing.
        machine.tick_one();
        assert_eq!(machine.fluid_mb(), 0);
        assert!(machine.insert_input(SqueezeInput::MenrilLog));
        for _ in 0..14 {
            machine.tick_one();
        }
        assert_eq!(machine.progress(), 14);
        assert_eq!(machine.fluid_mb(), 0);
        machine.tick_one();
        // Fifteen progress ticks spend 15 x 80 FE; completion (input
        // consumed, fluid+chunks emitted) lands on the next tick.
        assert_eq!(machine.progress(), 15);
        assert_eq!(machine.fluid_mb(), 0);
        assert_eq!(machine.energy(), 100_000 - 15 * 80);
        machine.tick_one();
        assert_eq!(machine.input(), 0);
        assert_eq!(machine.fluid(), ProcessFluid::MenrilResin);
        assert_eq!(machine.fluid_mb(), 1000);
        assert_eq!(machine.output_item(), ChunkItem::CrystalizedMenrilChunk);
        assert_eq!(machine.output_chunks(), 2);
        assert_eq!(machine.progress(), 0);
        assert_eq!(machine.energy(), 100_000 - 15 * 80);
        // Without energy the machine holds progress and spends nothing.
        let mut dry = MechanicalSqueezer::load(MechanicalSqueezerSaved {
            energy: 79,
            input: 1,
            ..MechanicalSqueezerSaved::default()
        });
        dry.tick_one();
        assert_eq!(dry.progress(), 0);
        assert_eq!(dry.energy(), 79);
        assert_eq!(dry.input(), 1);
        let mut paused = MechanicalSqueezer::load(MechanicalSqueezerSaved {
            progress: 7,
            input: 1,
            ..MechanicalSqueezerSaved::default()
        });
        paused.tick_one();
        assert_eq!(paused.progress(), 7);
        // Input stack clamps at the vanilla cap; a full tank refuses work.
        let mut stacked = MechanicalSqueezer::load(MechanicalSqueezerSaved {
            energy: 100_000,
            fluid: ProcessFluid::MenrilResin,
            fluid_mb: 100_000,
            input: 64,
            ..MechanicalSqueezerSaved::default()
        });
        assert!(!stacked.insert_input(SqueezeInput::MenrilLog));
        stacked.tick_one();
        assert_eq!(stacked.fluid_mb(), 100_000);
    }

    #[test]
    fn a_mechanical_drying_basin_dries_in_fifteen_powered_ticks() {
        // Upstream (mechanical_drying_basin crystalized menril recipe): 1000 mB
        // resin -> 1 crystalized block over 15 ticks at 80 FE/tick.
        assert_eq!(
            mech_drying_recipe(ProcessFluid::MenrilResin).map(|recipe| recipe.amount_mb),
            Some(1000)
        );
        let mut basin = MechanicalDryingBasin::load(MechanicalDryingBasinSaved {
            energy: 5000,
            ..MechanicalDryingBasinSaved::default()
        });
        assert!(basin.fill_fluid(ProcessFluid::MenrilResin));
        assert!(!basin.fill_fluid(ProcessFluid::MenrilResin));
        for _ in 0..15 {
            basin.tick_one();
        }
        assert_eq!(basin.fluid_mb(), 1000);
        assert_eq!(basin.output(), 0);
        basin.tick_one();
        assert_eq!(basin.fluid_mb(), 0);
        assert_eq!(basin.output(), 1);
        assert_eq!(basin.energy(), 5000 - 15 * 80);
        // Unpowered: progress holds, nothing drains.
        let mut unpowered = MechanicalDryingBasin::load(MechanicalDryingBasinSaved {
            fluid: ProcessFluid::MenrilResin,
            fluid_mb: 1000,
            progress: 3,
            ..MechanicalDryingBasinSaved::default()
        });
        unpowered.tick_one();
        assert_eq!(unpowered.progress(), 3);
        assert_eq!(unpowered.fluid_mb(), 1000);
        assert_eq!(unpowered.output(), 0);
    }

    #[test]
    fn the_mechanical_chorus_recipes_are_the_jars() {
        // Jar: mechanical_squeezer/base/liquid_chorus{,_proto}.json and
        // mechanical_drying_basin/base/crystalized_chorus_block.json.
        assert_eq!(
            SqueezeInput::from_id(MENRIL_LOG_ID),
            Some(SqueezeInput::MenrilLog)
        );
        assert_eq!(
            SqueezeInput::from_id(POPPED_CHORUS_FRUIT_ID),
            Some(SqueezeInput::PoppedChorusFruit)
        );
        assert_eq!(
            SqueezeInput::from_id(PROTO_CHORUS_ID),
            Some(SqueezeInput::ProtoChorus)
        );
        assert_eq!(SqueezeInput::from_id("minecraft:stone"), None);
        assert_eq!(SqueezeInput::PoppedChorusFruit.id(), POPPED_CHORUS_FRUIT_ID);
        let fruit = SqueezeInput::PoppedChorusFruit.recipe();
        assert_eq!(fruit.fluid, ProcessFluid::LiquidChorus);
        assert_eq!(fruit.amount_mb, CHORUS_MB_PER_SQUEEZE);
        assert_eq!(fruit.chunks_item, ChunkItem::CrystalizedChorusChunk);
        assert_eq!(fruit.guaranteed_chunks, 2);
        assert_eq!(fruit.ticks, 15);
        let proto = SqueezeInput::ProtoChorus.recipe();
        assert_eq!(proto.fluid, ProcessFluid::LiquidChorus);
        assert_eq!(proto.amount_mb, CHORUS_MB_PER_SQUEEZE);
        // The proto recipe ships two 50%-chance chunks only; chance outputs
        // are not carried, so nothing is guaranteed.
        assert_eq!(proto.guaranteed_chunks, 0);
        let log = SqueezeInput::MenrilLog.recipe();
        assert_eq!(log.fluid, ProcessFluid::MenrilResin);
        assert_eq!(log.amount_mb, RESIN_PER_MENRIL_LOG_MB);
        assert_eq!(log.chunks_item, ChunkItem::CrystalizedMenrilChunk);
        assert_eq!(log.guaranteed_chunks, GUARANTEED_CHUNKS_PER_MECH_SQUEEZE);
        assert_eq!(
            ChunkItem::CrystalizedChorusChunk.id(),
            CRYSTALIZED_CHORUS_CHUNK_ID
        );
        assert_eq!(
            ChunkItem::from_id(CRYSTALIZED_MENRIL_CHUNK_ID),
            Some(ChunkItem::CrystalizedMenrilChunk)
        );
        // The mechanical drying is the base recipe at the tenfold speed.
        assert_eq!(
            mech_drying_recipe(ProcessFluid::MenrilResin).map(|recipe| recipe.ticks),
            Some(15)
        );
        assert_eq!(
            mech_drying_recipe(ProcessFluid::LiquidChorus).map(|recipe| recipe.ticks),
            Some(30)
        );
        assert_eq!(mech_drying_recipe(ProcessFluid::Empty), None);
    }

    #[test]
    fn a_mechanical_squeezer_works_a_chorus_fruit_into_liquid_chorus() {
        let mut machine = MechanicalSqueezer::load(MechanicalSqueezerSaved {
            energy: 5000,
            ..MechanicalSqueezerSaved::default()
        });
        assert!(machine.insert_input(SqueezeInput::PoppedChorusFruit));
        // A different item is refused while the slot holds one.
        assert!(!machine.insert_input(SqueezeInput::MenrilLog));
        for _ in 0..15 {
            machine.tick_one();
        }
        assert_eq!(machine.progress(), 15);
        machine.tick_one();
        assert_eq!(machine.fluid(), ProcessFluid::LiquidChorus);
        assert_eq!(machine.fluid_mb(), CHORUS_MB_PER_SQUEEZE);
        assert_eq!(machine.output_item(), ChunkItem::CrystalizedChorusChunk);
        assert_eq!(machine.output_chunks(), 2);
        assert_eq!(machine.energy(), 5000 - 15 * 80);
    }

    #[test]
    fn a_mechanical_squeezer_keeps_one_fluid_identity_in_its_tank() {
        // The tank already holds menril resin: a chorus squeeze must not
        // start, because a tank holds one fluid.
        let mut machine = MechanicalSqueezer::load(MechanicalSqueezerSaved {
            energy: 5000,
            fluid: ProcessFluid::MenrilResin,
            fluid_mb: 1000,
            ..MechanicalSqueezerSaved::default()
        });
        assert!(machine.insert_input(SqueezeInput::PoppedChorusFruit));
        for _ in 0..20 {
            machine.tick_one();
        }
        assert_eq!(machine.progress(), 0);
        assert_eq!(machine.fluid(), ProcessFluid::MenrilResin);
        assert_eq!(machine.fluid_mb(), 1000);
        assert_eq!(machine.input(), 1);
    }

    #[test]
    fn a_mechanical_drying_basin_dries_chorus_over_thirty_powered_ticks() {
        let mut basin = MechanicalDryingBasin::load(MechanicalDryingBasinSaved {
            energy: 5000,
            ..MechanicalDryingBasinSaved::default()
        });
        assert!(basin.fill_fluid(ProcessFluid::LiquidChorus));
        assert!(!basin.fill_fluid(ProcessFluid::MenrilResin));
        for _ in 0..30 {
            basin.tick_one();
        }
        assert_eq!(basin.progress(), 30);
        assert_eq!(basin.output(), 0);
        basin.tick_one();
        assert_eq!(basin.fluid_mb(), 0);
        assert_eq!(basin.output(), 1);
        // The drained tank still names the fluid its output came from.
        assert_eq!(basin.fluid(), ProcessFluid::LiquidChorus);
        assert_eq!(basin.output_item(), Some(CRYSTALIZED_CHORUS_BLOCK_ID));
        assert_eq!(basin.energy(), 5000 - 30 * 80);
    }

    #[test]
    fn a_mechanical_machine_loads_its_saved_identities() {
        let squeezer = MechanicalSqueezer::load(MechanicalSqueezerSaved {
            energy: -5,
            fluid: ProcessFluid::LiquidChorus,
            fluid_mb: 125,
            progress: 7,
            input_item: SqueezeInput::ProtoChorus,
            input: 2,
            output_item: ChunkItem::CrystalizedChorusChunk,
            output_chunks: 4,
        });
        assert_eq!(squeezer.energy(), 0);
        assert_eq!(squeezer.fluid(), ProcessFluid::LiquidChorus);
        assert_eq!(squeezer.fluid_mb(), 125);
        assert_eq!(squeezer.progress(), 7);
        assert_eq!(squeezer.input_item(), SqueezeInput::ProtoChorus);
        assert_eq!(squeezer.input(), 2);
        assert_eq!(squeezer.output_item(), ChunkItem::CrystalizedChorusChunk);
        assert_eq!(squeezer.output_chunks(), 4);
    }

    #[test]
    fn an_inventory_count_sums_every_slot_exact_and_clamps_to_the_channel() {
        // Upstream's count aspect sums `getCount()` over every non-empty slot (0 for an
        // empty or absent inventory); the exact total is the readout, and only the
        // redstone level a cable network/work writer sees clamps to 0..15.
        assert_eq!(inventory_reading(InventoryAspect::Count, &[]), 0);
        assert_eq!(inventory_reading(InventoryAspect::Count, &[0, 0, 0]), 0);
        assert_eq!(inventory_reading(InventoryAspect::Count, &[7]), 7);
        assert_eq!(inventory_reading(InventoryAspect::Count, &[7, 0, 13]), 20);
        assert_eq!(inventory_count(&[64, 64, 64]), 192);
        assert_eq!(inventory_redstone_level(0), 0);
        assert_eq!(inventory_redstone_level(7), 7);
        assert_eq!(inventory_redstone_level(15), 15);
        assert_eq!(inventory_redstone_level(20), 15);
        assert_eq!(inventory_redstone_level(u64::MAX), 15);
    }

    #[test]
    fn a_machine_reader_is_a_known_part() {
        // Upstream's `PartTypeMachineReader` is placed like any other part item; the
        // cable must name it, or the item click cannot place one. (Slice 7 stores it
        // in the cable's saved compound, not a blockstate value: a seventh enum value
        // on six faces is 117,649 states, over the pin's 65,536-state block limit.)
        assert!(
            Part::from_name("machine_reader").is_some(),
            "the cable must accept a machine reader"
        );
        assert_eq!(
            Part::from_name("machine_reader").map(Part::name),
            Some("machine_reader")
        );
    }

    #[test]
    fn a_machine_reader_keeps_its_cable_active_and_lists_its_face() {
        // `status_for` counts any carried part; a machine reader is a part too, and the
        // recompute must find only its own faces (never sampling them as another reader).
        let parts = PartSlots::new()
            .with(2, Part::MachineReader)
            .with(3, Part::Reader)
            .with(5, Part::MachineReader);
        assert_eq!(
            status_for(PartSlots::new().with(2, Part::MachineReader), 12),
            Status::Active,
            "a cable carrying only a machine reader still has a part"
        );
        assert_eq!(parts.machine_reader_faces().collect::<Vec<_>>(), vec![2, 5]);
        assert_eq!(parts.reader_faces().collect::<Vec<_>>(), vec![3]);
        assert!(parts.has_part());
    }

    #[test]
    fn a_machine_writer_is_a_known_part() {
        // Upstream's `PartTypeMachineWriter` is the write half of the machine
        // family; at 1.38.2 it registers no aspects, so the port's one integer
        // channel is the FE count it tops the storage on its face up to. It is
        // stored in the cable's saved compound like the Machine Reader (the
        // same state census: a seventh `part_<face>` value is over the pin's
        // 65,536-state block limit).
        assert_eq!(Part::from_name("machine_writer"), Some(Part::MachineWriter));
        assert_eq!(Part::MachineWriter.name(), "machine_writer");
        assert!(Part::MachineWriter.saved_in_block_entity());
    }

    #[test]
    fn a_machine_writer_lists_its_face() {
        // The recompute and the info readout must find only the writer's own
        // faces, never sample them as a machine reader, and a cable carrying
        // only a writer still has a part.
        let parts = PartSlots::new()
            .with(1, Part::MachineWriter)
            .with(4, Part::MachineReader)
            .with(5, Part::MachineWriter);
        assert_eq!(parts.machine_writer_faces().collect::<Vec<_>>(), vec![1, 5]);
        assert_eq!(parts.machine_reader_faces().collect::<Vec<_>>(), vec![4]);
        assert_eq!(
            status_for(PartSlots::new().with(1, Part::MachineWriter), 5),
            Status::Active,
            "a cable carrying only a machine writer still has a part"
        );
    }

    #[test]
    fn the_energy_insert_rule_tops_up_to_the_channel() {
        // The writer keeps the storage on its face at the channel's FE count:
        // the channel's shortfall of what is stored, nothing at or above it
        // (channel 0 writes nothing - the differential's empty side).
        assert_eq!(energy_insert_amount(0, 0), 0);
        assert_eq!(energy_insert_amount(0, 5), 0);
        assert_eq!(energy_insert_amount(5, 0), 5);
        assert_eq!(energy_insert_amount(5, 5), 0);
        assert_eq!(energy_insert_amount(10, 5), 5);
        assert_eq!(energy_insert_amount(15, 14), 1);
        assert_eq!(energy_insert_amount(5, 6), 0);
    }

    #[test]
    fn the_machine_amount_aspect_round_trips_its_name() {
        // Slice 7 carries upstream's INTEGER_ENERGYSTORED (`Aspects.Read.Machine`,
        // property `amount`); slice 9 adds INTEGER_ENERGYCAPACITY (property
        // `capacity`, Aspects.java:643-647); slice 10 adds the energy booleans
        // `isfull`/`isempty`/`isnonempty` (Aspects.java:626-637); slice 11 adds
        // `fillratio` (Aspects.java:648-657). The caninsert/canextract and
        // applicability booleans do not parse here.
        assert_eq!(
            MachineAspect::ALL,
            [
                MachineAspect::Amount,
                MachineAspect::Capacity,
                MachineAspect::IsFull,
                MachineAspect::IsEmpty,
                MachineAspect::IsNonEmpty,
                MachineAspect::FillRatio,
                MachineAspect::Applicable,
                MachineAspect::CanInsert,
                MachineAspect::CanExtract,
            ]
        );
        assert_eq!(
            MachineAspect::from_name("amount"),
            Some(MachineAspect::Amount)
        );
        assert_eq!(MachineAspect::Amount.name(), "amount");
        assert_eq!(
            MachineAspect::from_name("capacity"),
            Some(MachineAspect::Capacity)
        );
        assert_eq!(MachineAspect::Capacity.name(), "capacity");
        assert_eq!(
            MachineAspect::from_name("isfull"),
            Some(MachineAspect::IsFull)
        );
        assert_eq!(MachineAspect::IsFull.name(), "isfull");
        assert_eq!(
            MachineAspect::from_name("isempty"),
            Some(MachineAspect::IsEmpty)
        );
        assert_eq!(MachineAspect::IsEmpty.name(), "isempty");
        assert_eq!(
            MachineAspect::from_name("isnonempty"),
            Some(MachineAspect::IsNonEmpty)
        );
        assert_eq!(MachineAspect::IsNonEmpty.name(), "isnonempty");
        assert_eq!(
            MachineAspect::from_name("fillratio"),
            Some(MachineAspect::FillRatio)
        );
        assert_eq!(MachineAspect::FillRatio.name(), "fillratio");
        assert_eq!(
            MachineAspect::from_name("caninsert"),
            Some(MachineAspect::CanInsert)
        );
        assert_eq!(
            MachineAspect::from_name("canextract"),
            Some(MachineAspect::CanExtract)
        );
        assert_eq!(
            MachineAspect::from_name("applicable"),
            Some(MachineAspect::Applicable)
        );
        assert_eq!(MachineAspect::from_name("isreceiver"), None);
        assert_eq!(MachineAspect::from_name("isprovider"), None);
        assert_eq!(MachineAspect::from_name("none"), None);
    }

    #[test]
    fn the_energy_role_booleans_read_presence_and_simulated_probes() {
        // Upstream (Aspects.java:606-625): applicable = a storage answers;
        // caninsert/canextract = a simulated 1-FE insert/extract succeeds.
        // Absent storage reads all false.
        assert_eq!(
            energy_role_reading(MachineAspect::Applicable, false, false, false),
            0
        );
        assert_eq!(
            energy_role_reading(MachineAspect::CanInsert, false, false, false),
            0
        );
        assert_eq!(
            energy_role_reading(MachineAspect::CanExtract, false, false, false),
            0
        );
        // Empty battery: applicable and can insert, cannot extract.
        assert_eq!(
            energy_role_reading(MachineAspect::Applicable, true, true, false),
            15
        );
        assert_eq!(
            energy_role_reading(MachineAspect::CanInsert, true, true, false),
            15
        );
        assert_eq!(
            energy_role_reading(MachineAspect::CanExtract, true, true, false),
            0
        );
        // Full battery: applicable and can extract, cannot insert.
        assert_eq!(
            energy_role_reading(MachineAspect::Applicable, true, false, true),
            15
        );
        assert_eq!(
            energy_role_reading(MachineAspect::CanInsert, true, false, true),
            0
        );
        assert_eq!(
            energy_role_reading(MachineAspect::CanExtract, true, false, true),
            15
        );
        // Generator-shaped handler (never inserts): no caninsert ever.
        assert_eq!(
            energy_role_reading(MachineAspect::CanInsert, true, false, false),
            0
        );
    }

    #[test]
    fn the_energy_booleans_read_15_or_0_from_amount_and_capacity() {
        // Upstream (Aspects.java:626-637): isfull = stored == max, isempty =
        // stored == 0, isnonempty = stored != 0, each requiring a storage; a
        // boolean reads 15/0 on the channel (the World Reader rule, slice 2).
        // Empty battery (0 of 1,000,000): isempty only.
        assert_eq!(machine_reading(MachineAspect::IsEmpty, 0, 1_000_000), 15);
        assert_eq!(machine_reading(MachineAspect::IsFull, 0, 1_000_000), 0);
        assert_eq!(machine_reading(MachineAspect::IsNonEmpty, 0, 1_000_000), 0);
        // Full battery (1,000,000 of 1,000,000): isfull and isnonempty.
        assert_eq!(
            machine_reading(MachineAspect::IsFull, 1_000_000, 1_000_000),
            15
        );
        assert_eq!(
            machine_reading(MachineAspect::IsEmpty, 1_000_000, 1_000_000),
            0
        );
        assert_eq!(
            machine_reading(MachineAspect::IsNonEmpty, 1_000_000, 1_000_000),
            15
        );
        // Partial charge: isnonempty only.
        assert_eq!(
            machine_reading(MachineAspect::IsNonEmpty, 500_000, 1_000_000),
            15
        );
        assert_eq!(
            machine_reading(MachineAspect::IsFull, 500_000, 1_000_000),
            0
        );
        assert_eq!(
            machine_reading(MachineAspect::IsEmpty, 500_000, 1_000_000),
            0
        );
        // Absent storage answers (0, 0) here: all three false, as upstream's
        // null storage reads. (A present 0-capacity buffer would read isfull
        // and isempty true upstream; no buffer this package declares has
        // capacity 0 - recorded deviation.)
        assert_eq!(machine_reading(MachineAspect::IsFull, 0, 0), 0);
        assert_eq!(machine_reading(MachineAspect::IsEmpty, 0, 0), 0);
        assert_eq!(machine_reading(MachineAspect::IsNonEmpty, 0, 0), 0);
        // The channel keeps the boolean's 15/0.
        assert_eq!(
            machine_redstone_level(machine_reading(MachineAspect::IsFull, 1_000_000, 1_000_000)),
            15
        );
        assert_eq!(
            machine_redstone_level(machine_reading(MachineAspect::IsEmpty, 0, 1_000_000)),
            15
        );
        assert_eq!(
            machine_redstone_level(machine_reading(MachineAspect::IsNonEmpty, 0, 1_000_000)),
            0
        );
    }

    #[test]
    fn the_fillratio_reads_the_stored_share_of_the_capacity() {
        // Upstream's fillratio double (Aspects.java:648-657): stored / capacity
        // as a double, 0.0 for an absent storage and 0.0 when capacity is 0.
        // The port's info readout prints this quotient exactly (Rust f64
        // Display: 0.5 / 1 / 0); the channel carries round(ratio * 15).
        assert_eq!(
            MachineAspect::from_name("fillratio"),
            Some(MachineAspect::FillRatio)
        );
        assert_eq!(MachineAspect::FillRatio.name(), "fillratio");
        assert_eq!(machine_fill_ratio(500_000, 1_000_000), 0.5);
        assert_eq!(machine_fill_ratio(1_000_000, 1_000_000), 1.0);
        assert_eq!(machine_fill_ratio(0, 1_000_000), 0.0);
        assert_eq!(machine_fill_ratio(32_000, 32_000), 1.0);
        assert_eq!(machine_fill_ratio(16_000, 32_000), 0.5);
        // Capacity-0 edge (upstream's explicit guard) and absent storage.
        assert_eq!(machine_fill_ratio(0, 0), 0.0);
        assert_eq!(machine_fill_ratio(7, 0), 0.0);
        // Channel clamp: round(ratio * 15), saturated at 15.
        assert_eq!(
            machine_reading(MachineAspect::FillRatio, 500_000, 1_000_000),
            8
        );
        assert_eq!(
            machine_reading(MachineAspect::FillRatio, 1_000_000, 1_000_000),
            15
        );
        assert_eq!(machine_reading(MachineAspect::FillRatio, 0, 1_000_000), 0);
        assert_eq!(machine_reading(MachineAspect::FillRatio, 0, 0), 0);
        assert_eq!(
            machine_redstone_level(machine_reading(
                MachineAspect::FillRatio,
                500_000,
                1_000_000
            )),
            8
        );
    }

    #[test]
    fn a_stored_energy_amount_is_exact_and_clamps_to_the_channel() {
        // Upstream's amount aspect reads the target storage's stored energy (0 for an
        // absent storage); the exact FE stays the readout, and only the redstone level
        // a cable network sees clamps to 0..15.
        assert_eq!(machine_reading(MachineAspect::Amount, 0, 0), 0);
        assert_eq!(machine_reading(MachineAspect::Amount, 7, 0), 7);
        assert_eq!(machine_reading(MachineAspect::Amount, 500_000, 0), 500_000);
        assert_eq!(
            machine_reading(MachineAspect::Amount, u32::MAX, 0),
            u64::from(u32::MAX)
        );
        assert_eq!(machine_redstone_level(0), 0);
        assert_eq!(machine_redstone_level(7), 7);
        assert_eq!(machine_redstone_level(15), 15);
        assert_eq!(machine_redstone_level(500_000), 15);
        assert_eq!(machine_redstone_level(u64::MAX), 15);
    }

    #[test]
    fn a_capacity_aspect_reads_the_declared_buffer_capacity_exactly() {
        // Upstream's INTEGER_ENERGYCAPACITY reads the target storage's
        // getMaxEnergyStored() (0 for an absent storage), independent of the
        // stored amount: the battery's declared 1,000,000 and the generator's
        // declared 32,000 read exact while the channel clamps to 15.
        assert_eq!(machine_reading(MachineAspect::Capacity, 0, 0), 0);
        assert_eq!(
            machine_reading(MachineAspect::Capacity, 500_000, 1_000_000),
            1_000_000
        );
        assert_eq!(
            machine_reading(MachineAspect::Capacity, 32_000, 32_000),
            32_000
        );
        assert_eq!(
            machine_reading(MachineAspect::Capacity, 0, u32::MAX),
            u64::from(u32::MAX)
        );
        assert_eq!(
            machine_redstone_level(machine_reading(MachineAspect::Capacity, 500_000, 1_000_000)),
            15
        );
    }

    #[test]
    fn the_energy_battery_buffer_matches_upstream_defaults() {
        // Upstream defaults (BlockEnergyBatteryConfig): capacity 1,000,000 FE, and an
        // extract/release rate of max(capacity / 2000, 2000) FE per call - 2,000 at the
        // default capacity. receiveEnergy has no per-call limit beyond the room left.
        assert_eq!(BATTERY_CAPACITY, 1_000_000);
        assert_eq!(battery_energy_per_tick(BATTERY_CAPACITY), 2_000);
        assert_eq!(battery_energy_per_tick(8_000_000), 4_000);
        assert_eq!(battery_energy_per_tick(0), 2_000);
    }

    #[test]
    fn a_powered_battery_exports_one_tick_of_energy() {
        // Upstream BlockEntityEnergyBattery.Ticker (:173-179): with energy stored
        // AND a neighbour signal, the battery pushes
        // min(getEnergyPerTick(), stored) at its neighbours and then takes back
        // from itself exactly what they accepted (extractEnergy, :145-155); with
        // no signal, or with nothing stored, it exports nothing at all.
        assert_eq!(battery_export_amount(500_000, BATTERY_CAPACITY, false), 0);
        assert_eq!(battery_export_amount(0, BATTERY_CAPACITY, true), 0);
        assert_eq!(
            battery_export_amount(500_000, BATTERY_CAPACITY, true),
            2_000
        );
        assert_eq!(battery_export_amount(1_500, BATTERY_CAPACITY, true), 1_500);
        assert_eq!(battery_export_amount(8_000_000, 8_000_000, true), 4_000);
    }

    #[test]
    fn a_broken_battery_carries_its_charge_clamped_to_its_buffer() {
        // Upstream's `copy_energy_battery_data` loot function moves a broken
        // battery's stored energy onto its item; an empty battery's item
        // carries nothing and a payload beyond the declared buffer clamps.
        assert_eq!(
            battery_carried_energy(500_000, BATTERY_CAPACITY),
            Some(500_000)
        );
        assert_eq!(battery_carried_energy(0, BATTERY_CAPACITY), None);
        assert_eq!(
            battery_carried_energy(2_000_000, BATTERY_CAPACITY),
            Some(BATTERY_CAPACITY)
        );
        assert_eq!(battery_carried_energy(-5, BATTERY_CAPACITY), None);
    }

    #[test]
    fn a_placed_battery_keeps_its_carried_charge_clamped() {
        // A placed battery's carried payload clamps to the declared buffer,
        // as `FluidTank.setFluid` clamps a loaded tank amount.
        assert_eq!(battery_restored_energy(500_000, BATTERY_CAPACITY), 500_000);
        assert_eq!(
            battery_restored_energy(2_000_000, BATTERY_CAPACITY),
            BATTERY_CAPACITY
        );
        assert_eq!(battery_restored_energy(-5, BATTERY_CAPACITY), 0);
    }

    #[test]
    fn a_coal_generator_burns_a_coal_at_upstreams_rate() {
        // Upstream (BlockEntityCoalGenerator.Ticker): the first tick after fuel is
        // present only LOADS it (no FE that tick); each following tick burns one tick
        // and generates energyPerTick (20 FE) FE. A 3-tick fuel stands in for coal's
        // real 1600 here so the load/burn/complete cycle is pinned in three steps.
        assert_eq!(GENERATOR_FE_PER_TICK, 20);
        assert_eq!(COAL_BURN_TICKS, 1600);
        assert_eq!(GENERATOR_CAPACITY, 32_000);
        let mut generator = CoalGenerator::default();
        assert_eq!(generator.insert_fuel(1), 1);
        generator.tick(3);
        assert_eq!(generator.energy(), 0, "the load tick generates nothing");
        assert_eq!(generator.fuel(), 0, "the coal left the slot when it loaded");
        assert_eq!(generator.burning(), 0);
        assert_eq!(generator.burning_max(), 3);
        generator.tick(3);
        assert_eq!(generator.energy(), 20);
        assert_eq!(generator.burning(), 1);
        generator.tick(3);
        generator.tick(3);
        assert_eq!(generator.energy(), 60, "three burning ticks at 20 FE each");
        assert_eq!(generator.burning(), 0, "the burn is complete");
        assert_eq!(generator.burning_max(), 0);
        generator.tick(3);
        assert_eq!(
            generator.energy(),
            60,
            "an unfuelled generator generates nothing"
        );
    }

    #[test]
    fn one_coal_generates_exactly_the_buffer_capacity() {
        // Vanilla coal smelts for 1600 ticks; at 20 FE/tick one coal is exactly
        // 32,000 FE, which is also the declared buffer capacity (the gate's
        // derived size, not an invented larger store).
        let mut generator = CoalGenerator::default();
        assert_eq!(generator.insert_fuel(1), 1);
        generator.tick(COAL_BURN_TICKS);
        for _ in 0..COAL_BURN_TICKS {
            generator.tick(COAL_BURN_TICKS);
        }
        assert_eq!(generator.energy(), GENERATOR_CAPACITY);
        assert_eq!(generator.burning(), 0);
        assert_eq!(generator.burning_max(), 0);
    }

    #[test]
    fn a_coal_generator_pauses_when_its_buffer_cannot_take_this_tick() {
        // Upstream's canAddEnergy(20) gate wraps load AND burn: with less than one
        // tick's generation of room left, neither happens (no fuel is consumed,
        // no burn progress is made). The last 20 FE of room still burn.
        let mut full = CoalGenerator::load(GENERATOR_CAPACITY, 1, 0, 0);
        full.tick(COAL_BURN_TICKS);
        assert_eq!(full.energy(), GENERATOR_CAPACITY);
        assert_eq!(full.fuel(), 1, "a full buffer does not load the next coal");

        let mut almost_full = CoalGenerator::load(GENERATOR_CAPACITY - 10, 0, 5, 1600);
        almost_full.tick(COAL_BURN_TICKS);
        assert_eq!(almost_full.energy(), GENERATOR_CAPACITY - 10);
        assert_eq!(
            almost_full.burning(),
            5,
            "burn progress freezes at the gate"
        );

        let mut last_tick = CoalGenerator::load(GENERATOR_CAPACITY - 20, 0, 1599, 1600);
        last_tick.tick(COAL_BURN_TICKS);
        assert_eq!(last_tick.energy(), GENERATOR_CAPACITY);
        assert_eq!(last_tick.burning(), 0);
    }

    #[test]
    fn a_coal_generator_clamps_its_fuel_slot_and_its_saved_state() {
        // Upstream's fuel slot is one stack of 64 (INVENTORY_SIZE 1, max stack 64):
        // inserting more coal than fits stores only what fits.
        let mut generator = CoalGenerator::default();
        assert_eq!(GENERATOR_FUEL_MAX, 64);
        assert_eq!(generator.insert_fuel(100), 64);
        assert_eq!(generator.fuel(), 64);
        assert_eq!(
            generator.insert_fuel(1),
            0,
            "a full slot takes no more coal"
        );
        assert_eq!(
            generator.insert_fuel(-5),
            0,
            "a negative insert adds nothing"
        );
        assert_eq!(generator.fuel(), 64);

        // Saved state outside the declared ranges clamps on load, as the battery's
        // saved energy clamps at 0 in the pin backend.
        let clamped = CoalGenerator::load(999_999, 100, 50, 10);
        assert_eq!(clamped.energy(), GENERATOR_CAPACITY);
        assert_eq!(clamped.fuel(), GENERATOR_FUEL_MAX);
        assert_eq!(clamped.burning(), 10);
        assert_eq!(clamped.burning_max(), 10);
        let empty = CoalGenerator::load(-1, -1, -1, -1);
        assert_eq!(empty.energy(), 0);
        assert_eq!(empty.fuel(), 0);
        assert_eq!(empty.burning(), 0);
        assert_eq!(empty.burning_max(), 0);
    }
    #[test]
    fn a_menril_sapling_advances_stage_then_grows_only_on_soil() {
        // Vanilla SaplingBlock (upstream's menril sapling, BlockMenrilSaplingConfig:38-42):
        // a random tick on stage 0 advances the stage; on stage 1 it grows the tree.
        // Either step needs soil it can stand on, with grass-or-dirt under the stump's
        // four side cells (TrunkPlacerMenril:49-54); off soil nothing happens.
        assert_eq!(
            sapling_random_tick(0, true),
            SaplingRandomTick::AdvanceStage
        );
        assert_eq!(sapling_random_tick(1, true), SaplingRandomTick::GrowTree);
        assert_eq!(sapling_random_tick(0, false), SaplingRandomTick::Hold);
        assert_eq!(sapling_random_tick(1, false), SaplingRandomTick::Hold);
        assert!(menril_can_grow("minecraft:dirt", true));
        assert!(menril_can_grow("minecraft:grass_block", true));
        assert!(!menril_can_grow("minecraft:dirt", false));
        assert!(!menril_can_grow("minecraft:stone", true));
        assert!(!menril_can_grow("minecraft:air", true));
    }

    #[test]
    fn a_menril_tree_at_minimum_height_has_the_placer_shape() {
        // Upstream tree_menril.json: base_height 5, wider 3 (the minimum the random
        // 5..=9 height range can draw; the range itself is not carried). The placer
        // writes a stump cross at the sapling level, the base trunk, then a wider
        // cross per wider level (TrunkPlacerMenril:62-90), and foliage rows of
        // radius 1/2/2/2/2/1 from the attachment at base+8 with corners skipped
        // (FoliagePlacerMenril:33-47), into air only.
        let base: Pos = [10, 100, -5];
        let tree = menril_tree_at(base);
        assert_eq!(tree.logs.len(), 24);
        assert_eq!(tree.leaves.len(), 76);
        for cell in [
            [10, 100, -5],
            [10, 104, -5],
            [10, 107, -5],
            [9, 100, -5],
            [11, 100, -5],
            [10, 100, -4],
            [10, 100, -6],
            [10, 105, -6],
            [11, 107, -5],
        ] {
            assert!(tree.logs.contains(&cell), "log at {cell:?}");
        }
        assert!(!tree.logs.contains(&[10, 108, -5]));
        for cell in [[10, 108, -4], [12, 104, -5], [9, 103, -5], [10, 103, -4]] {
            assert!(tree.leaves.contains(&cell), "leaves at {cell:?}");
        }
        assert!(!tree.leaves.contains(&[12, 104, -7]), "corners are skipped");
        assert!(
            !tree.leaves.contains(&[10, 108, -5]),
            "the centre stays air"
        );
        assert!(
            !tree.leaves.contains(&[10, 105, -6]),
            "a wider arm is a log, not leaves"
        );
        assert!(
            tree.logs.iter().all(|cell| !tree.leaves.contains(cell)),
            "no cell is both log and leaves"
        );
    }

    #[test]
    fn the_menril_woodset_is_exactly_the_jar_ids() {
        // Slice 10 gate (jar blockstates/lang): the twelve wood blocks and
        // the berries item, nothing invented; slice 27 adds the two wall
        // torches the pin's standing/wall pair now expresses.
        assert_eq!(MENRIL_WOODSET_BLOCKS.len(), 14);
        for id in [
            "integrateddynamics:menril_planks",
            "integrateddynamics:menril_planks_stairs",
            "integrateddynamics:menril_slab",
            "integrateddynamics:menril_door",
            "integrateddynamics:menril_fence",
            "integrateddynamics:menril_fence_gate",
            "integrateddynamics:menril_log_stripped",
            "integrateddynamics:menril_wood",
            "integrateddynamics:menril_wood_stripped",
            "integrateddynamics:menril_log_filled",
            "integrateddynamics:menril_torch",
            "integrateddynamics:menril_torch_stone",
            "integrateddynamics:menril_torch_wall",
            "integrateddynamics:menril_torch_stone_wall",
        ] {
            assert!(menril_woodset_block(id).is_some(), "{id} is landed");
        }
        assert_eq!(
            MENRIL_BERRIES_ID, "integrateddynamics:menril_berries",
            "berries item id from the jar lang/model"
        );
    }

    #[test]
    fn undeclared_and_blocked_woodset_ids_are_refused() {
        // The refusal edge: invented ids must not resolve. Slice 27 landed
        // the wall torches, so the refusal example is an id the jar never had.
        assert_eq!(
            menril_woodset_block("integrateddynamics:menril_button"),
            None
        );
        assert_eq!(
            menril_woodset_block("integrateddynamics:menril_berries"),
            None
        );
        assert_eq!(
            menril_woodset_block("integrateddynamics:menril_plank"),
            None
        );
        assert_eq!(menril_woodset_block("minecraft:oak_planks"), None);
        assert_eq!(menril_woodset_block(""), None);
    }

    #[test]
    fn menril_torch_light_is_the_vanilla_torch_level() {
        // The torch-template light route (spirit_fire precedent): the two
        // floor torches and (slice 27) their wall forms emit vanilla torch
        // light.
        assert_eq!(
            menril_torch_light("integrateddynamics:menril_torch"),
            Some(14)
        );
        assert_eq!(
            menril_torch_light("integrateddynamics:menril_torch_stone"),
            Some(14)
        );
        assert_eq!(
            menril_torch_light("integrateddynamics:menril_torch_wall"),
            Some(14)
        );
        assert_eq!(
            menril_torch_light("integrateddynamics:menril_torch_stone_wall"),
            Some(14)
        );
        assert_eq!(menril_torch_light("integrateddynamics:menril_planks"), None);
    }

    #[test]
    fn the_crystalized_menril_variants_are_exactly_the_jar_ids() {
        // Slice 22 gate (jar blockstates/models/loot/recipes/lang): the five
        // variant blocks beside the carried crystalized block, nothing
        // invented. Chorus variants exist in the jar but are out of scope.
        assert_eq!(CRYSTALIZED_MENRIL_VARIANTS.len(), 5);
        for id in [
            "integrateddynamics:crystalized_menril_block_slab",
            "integrateddynamics:crystalized_menril_block_stairs",
            "integrateddynamics:crystalized_menril_brick",
            "integrateddynamics:crystalized_menril_brick_slab",
            "integrateddynamics:crystalized_menril_brick_stairs",
        ] {
            assert!(crystalized_menril_variant(id).is_some(), "{id} is landed");
        }
    }

    #[test]
    fn the_crystalized_parent_block_and_unknown_ids_are_not_variants() {
        // The parent block has been carried since slice 14; it is not one of
        // the variants. The chorus family and ids the jar never had must not
        // resolve.
        assert_eq!(
            crystalized_menril_variant("integrateddynamics:crystalized_menril_block"),
            None
        );
        assert_eq!(
            crystalized_menril_variant("integrateddynamics:crystalized_chorus_brick"),
            None
        );
        assert_eq!(
            crystalized_menril_variant("minecraft:stone_brick_stairs"),
            None
        );
        assert_eq!(crystalized_menril_variant(""), None);
    }

    #[test]
    fn the_crystalized_chorus_variants_are_exactly_the_jar_ids() {
        // Slice 23 gate (jar blockstates/models/loot/recipes/lang): the six
        // chorus blocks the jar ships, nothing invented.
        assert_eq!(CRYSTALIZED_CHORUS_VARIANTS.len(), 6);
        for id in [
            "integrateddynamics:crystalized_chorus_block",
            "integrateddynamics:crystalized_chorus_block_slab",
            "integrateddynamics:crystalized_chorus_block_stairs",
            "integrateddynamics:crystalized_chorus_brick",
            "integrateddynamics:crystalized_chorus_brick_slab",
            "integrateddynamics:crystalized_chorus_brick_stairs",
        ] {
            assert!(crystalized_chorus_variant(id).is_some(), "{id} is landed");
        }
    }

    #[test]
    fn an_entity_reader_is_a_known_part() {
        // Upstream's `PartTypeEntityReader` is placed like any other part item; the
        // cable must name it, or the item click cannot place one. (Slice 31 stores it
        // in the cable's saved compound like the Machine Reader: a seventh enum value
        // on six faces is 117,649 states, over the pin's 65,536-state block limit.)
        assert!(
            Part::from_name("entity_reader").is_some(),
            "the cable must accept an entity reader"
        );
        assert_eq!(
            Part::from_name("entity_reader").map(Part::name),
            Some("entity_reader")
        );
    }

    #[test]
    fn an_entity_reader_keeps_its_cable_active_and_lists_its_face() {
        // `status_for` counts any carried part; an entity reader is a part too, and the
        // recompute must find only its own faces (never sampling them as another reader).
        let parts = PartSlots::new()
            .with(1, Part::EntityReader)
            .with(3, Part::Reader)
            .with(4, Part::EntityReader);
        assert_eq!(
            status_for(PartSlots::new().with(1, Part::EntityReader), 12),
            Status::Active,
            "a cable carrying only an entity reader still has a part"
        );
        assert_eq!(parts.entity_reader_faces().collect::<Vec<_>>(), vec![1, 4]);
        assert_eq!(parts.reader_faces().collect::<Vec<_>>(), vec![3]);
        assert!(parts.has_part());
    }

    #[test]
    fn the_item_frame_rotation_aspect_round_trips_its_name() {
        // Aspects.java:214-217 INTEGER_ITEMFRAMEROTATION (property `itemframerotation`)
        // is the Entity Reader's one integer aspect; the list/object/itemstack aspects
        // (`entities`, `players`, `entity`, `itemframecontents`) need typed values and
        // do not parse here.
        assert_eq!(EntityAspect::ALL, [EntityAspect::ItemFrameRotation]);
        assert_eq!(
            EntityAspect::from_name("itemframerotation"),
            Some(EntityAspect::ItemFrameRotation)
        );
        assert_eq!(EntityAspect::ItemFrameRotation.name(), "itemframerotation");
        assert_eq!(EntityAspect::from_name("entities"), None);
    }

    #[test]
    fn an_item_frame_rotation_reads_exact_and_carries_its_level() {
        // Upstream's PROP_GET_ITEMFRAME reads `itemFrame.getRotation()` (0..7) and 0
        // for no frame; the exact value is the readout and the channel is its 0..15
        // redstone level.
        assert_eq!(entity_reading(EntityAspect::ItemFrameRotation, 3), 3);
        assert_eq!(entity_reading(EntityAspect::ItemFrameRotation, 0), 0);
        assert_eq!(entity_reading(EntityAspect::ItemFrameRotation, 7), 7);
        assert_eq!(entity_redstone_level(3), 3);
        assert_eq!(entity_redstone_level(20), 15);
    }

    #[test]
    fn the_entity_write_rule_wraps_to_the_frames_eight_rotations() {
        // Upstream's Entity Writer registers no aspects at 1.38.2, so the write
        // is the port's symmetric half of the Entity Reader: the channel's
        // integer is the frame rotation, wrapped to the frame's eight positions
        // as vanilla's `ItemFrame.setRotation` does (`rotation % 8`, the pin's
        // documented domain). Channel 3 -> 3 is the e2e's value; 8 is a full
        // turn -> 0, and the channel's 0..15 range wraps 15 -> 7.
        assert_eq!(entity_written_rotation(0), 0);
        assert_eq!(entity_written_rotation(3), 3);
        assert_eq!(entity_written_rotation(7), 7);
        assert_eq!(entity_written_rotation(8), 0);
        assert_eq!(entity_written_rotation(15), 7);
    }

    #[test]
    fn an_entity_writer_is_a_known_part() {
        // Upstream's `PartTypeEntityWriter` is the write half of the entity
        // family; at 1.38.2 it registers no aspects (an empty list), so the
        // port's one integer channel is the rotation it writes into the item
        // frames on its face. It is stored in the cable's saved compound like
        // the Entity Reader (the same state census).
        assert_eq!(Part::from_name("entity_writer"), Some(Part::EntityWriter));
        assert_eq!(Part::EntityWriter.name(), "entity_writer");
        assert!(Part::EntityWriter.saved_in_block_entity());
    }

    #[test]
    fn an_entity_writer_lists_its_face() {
        // The recompute and the info readout must find only the writer's own
        // faces, never sample them as an entity reader, and a cable carrying
        // only a writer still has a part.
        let parts = PartSlots::new()
            .with(1, Part::EntityWriter)
            .with(4, Part::EntityReader)
            .with(5, Part::EntityWriter);
        assert_eq!(parts.entity_writer_faces().collect::<Vec<_>>(), vec![1, 5]);
        assert_eq!(parts.entity_reader_faces().collect::<Vec<_>>(), vec![4]);
        assert_eq!(
            status_for(PartSlots::new().with(1, Part::EntityWriter), 5),
            Status::Active,
            "a cable carrying only an entity writer still has a part"
        );
    }

    #[test]
    fn a_block_reads_its_position_light_and_presence_exact_and_carries_the_clamp() {
        // Upstream's Block PROP_GET is `PartTarget.getTarget().getPos()`: the position
        // is the block on the reader's face, the light is `getMaxLocalRawBrightness`
        // there, and `block` is `getBlock() != Blocks.AIR`. The exact integer is the
        // readout; the channel clamps it to 0..15.
        let glowstone = BlockView {
            pos: [201, 102, 202],
            light: 15,
            non_air: true,
        };
        assert_eq!(block_reading(BlockAspect::PosX, glowstone), 201);
        assert_eq!(block_reading(BlockAspect::PosY, glowstone), 102);
        assert_eq!(block_reading(BlockAspect::PosZ, glowstone), 202);
        assert_eq!(block_reading(BlockAspect::Light, glowstone), 15);
        assert_eq!(block_reading(BlockAspect::Block, glowstone), 15);
        assert_eq!(block_redstone_level(201), 15);
        assert_eq!(block_redstone_level(15), 15);
        assert_eq!(block_redstone_level(14), 14);
        let stone = BlockView {
            light: 0,
            ..glowstone
        };
        assert_eq!(block_reading(BlockAspect::Light, stone), 0);
        assert_eq!(block_reading(BlockAspect::Block, stone), 15);
        assert_eq!(block_reading(BlockAspect::PosX, stone), 201);
        let air = BlockView {
            non_air: false,
            ..stone
        };
        assert_eq!(block_reading(BlockAspect::Block, air), 0);
        // A negative coordinate stays exact and clamps to 0 on the channel.
        let negative = BlockView {
            pos: [-5, -60, 7],
            ..air
        };
        assert_eq!(block_reading(BlockAspect::PosY, negative), -60);
        assert_eq!(block_redstone_level(-60), 0);
    }

    #[test]
    fn a_block_reader_is_a_known_part() {
        // Upstream's `PartTypeBlockReader` is placed like any other part item; the
        // cable must name it, or the item click cannot place one. (Slice 32 stores it
        // in the cable's saved compound like the Machine and Entity Readers: a ninth
        // enum value on six faces is far over the pin's 65,536-state block limit.)
        assert!(
            Part::from_name("block_reader").is_some(),
            "the cable must accept a block reader"
        );
        assert_eq!(
            Part::from_name("block_reader").map(Part::name),
            Some("block_reader")
        );
    }

    #[test]
    fn a_block_reader_keeps_its_cable_active_and_lists_its_face() {
        // `status_for` counts any carried part; a block reader is a part too, and the
        // recompute must find only its own faces (never sampling them as another reader).
        let parts = PartSlots::new()
            .with(1, Part::BlockReader)
            .with(3, Part::Reader)
            .with(4, Part::BlockReader);
        assert_eq!(
            status_for(PartSlots::new().with(1, Part::BlockReader), 12),
            Status::Active,
            "a cable carrying only a block reader still has a part"
        );
        assert_eq!(parts.block_reader_faces().collect::<Vec<_>>(), vec![1, 4]);
        assert_eq!(parts.reader_faces().collect::<Vec<_>>(), vec![3]);
        assert!(parts.has_part());
    }

    #[test]
    fn a_block_string_aspect_keeps_its_exact_text_and_carries_no_redstone_level() {
        // Aspects.java:162-165 dimension is `world.dimension().location().toString()`;
        // :200-207 biome is the biome key at the target. Both are string typed values
        // with no redstone conversion upstream (the writer's value aspects are
        // boolean and integer only), so the channel reads 0.
        let view = BlockTextView {
            dimension: "minecraft:the_end".to_owned(),
            biome: Some("minecraft:plains".to_owned()),
        };
        assert_eq!(
            block_text_reading(BlockAspect::Dimension, &view),
            Some("minecraft:the_end")
        );
        assert_eq!(
            block_text_reading(BlockAspect::Biome, &view),
            Some("minecraft:plains")
        );
        // An absent biome (an unloaded position) reads the empty string.
        let absent = BlockTextView {
            dimension: "minecraft:the_end".to_owned(),
            biome: None,
        };
        assert_eq!(block_text_reading(BlockAspect::Biome, &absent), Some(""));
        // A channel aspect has no string reading.
        assert_eq!(block_text_reading(BlockAspect::PosX, &absent), None);
        assert_eq!(block_text_reading(BlockAspect::Block, &absent), None);
        let target = BlockView {
            pos: [201, 102, 202],
            light: 15,
            non_air: true,
        };
        assert_eq!(block_reading(BlockAspect::Dimension, target), 0);
        assert_eq!(
            block_redstone_level(block_reading(BlockAspect::Dimension, target)),
            0
        );
        assert_eq!(block_reading(BlockAspect::Biome, target), 0);
    }

    #[test]
    fn the_block_aspects_round_trip_their_names() {
        // Aspects.java:157-208 lists the block aspects `block`, `dimension`, `posx`,
        // `posy`, `posz`, the block object, `tile` (NBT), `biome` and `light`; the
        // carried seven are the five channel values plus the two strings.
        assert_eq!(BlockAspect::ALL.len(), 7);
        for aspect in BlockAspect::ALL {
            assert_eq!(BlockAspect::from_name(aspect.name()), Some(aspect));
        }
        assert_eq!(
            BlockAspect::from_name("dimension"),
            Some(BlockAspect::Dimension)
        );
        assert_eq!(BlockAspect::from_name("biome"), Some(BlockAspect::Biome));
        assert_eq!(BlockAspect::from_name("tile"), None);
        assert_eq!(BlockAspect::from_name("none"), None);
    }

    #[test]
    fn the_two_crystalized_families_refuse_each_others_ids() {
        // The menril and chorus families are separate tables: an id of one
        // never resolves in the other, and unknown ids never resolve.
        assert_eq!(
            crystalized_chorus_variant("integrateddynamics:crystalized_menril_block_slab"),
            None
        );
        assert_eq!(
            crystalized_menril_variant("integrateddynamics:crystalized_chorus_block_slab"),
            None
        );
        assert_eq!(
            crystalized_chorus_variant("integrateddynamics:crystalized_menril_block"),
            None
        );
        assert_eq!(
            crystalized_chorus_variant("minecraft:stone_brick_stairs"),
            None
        );
        assert_eq!(crystalized_chorus_variant(""), None);
    }

    #[test]
    fn the_audio_aspects_round_trip_their_names() {
        // Aspects.Read.Audio registers one aspect per NoteBlockInstrument; the
        // target game's instrument list is the port's 27.
        assert_eq!(AUDIO_INSTRUMENTS.len(), 27);
        for (index, name) in AUDIO_INSTRUMENTS.iter().enumerate() {
            let aspect = AudioAspect::from_name(name).expect("a listed instrument is an aspect");
            assert_eq!(aspect.name(), *name);
            assert_eq!(usize::from(aspect.index()), index);
        }
        assert_eq!(AudioAspect::from_name("none"), None);
        assert_eq!(AudioAspect::from_name("theremin"), None);
        assert_eq!(AudioAspect::from_index(27), None);
    }

    #[test]
    fn an_audio_aspect_reads_only_its_own_instrument() {
        let harp = AudioAspect::from_name("harp").expect("harp is an instrument");
        let snare = AudioAspect::from_name("snare").expect("snare is an instrument");
        let plays = [NotePlay {
            instrument: harp.index(),
            pos: [0, 0, 0],
            note: 12,
        }];
        assert_eq!(audio_reading(harp, &plays, [0, 0, 0]), 12);
        // The instrument map is per instrument: a snare aspect has no event.
        assert_eq!(audio_reading(snare, &plays, [0, 0, 0]), -1);
    }

    #[test]
    fn the_newest_play_of_an_instrument_wins() {
        let harp = AudioAspect::from_name("harp").expect("harp is an instrument");
        let plays = [
            NotePlay {
                instrument: harp.index(),
                pos: [0, 0, 0],
                note: 7,
            },
            NotePlay {
                instrument: harp.index(),
                pos: [0, 0, 0],
                note: 12,
            },
        ];
        // The support module keeps the list newest first.
        assert_eq!(audio_reading(harp, &plays, [0, 0, 0]), 7);
    }

    #[test]
    fn a_play_outside_the_range_is_not_read() {
        let harp = AudioAspect::from_name("harp").expect("harp is an instrument");
        let at = |x: i32| {
            [NotePlay {
                instrument: harp.index(),
                pos: [x, 0, 0],
                note: 3,
            }]
        };
        // The range is upstream's default aspect property, 64 blocks, measured
        // from the reader's target block (AspectReadBuilders.Audio compares to
        // input.getLeft().getTarget().getPos()).
        assert_eq!(audio_reading(harp, &at(64), [0, 0, 0]), 3);
        assert_eq!(audio_reading(harp, &at(65), [0, 0, 0]), -1);
    }

    #[test]
    fn an_audio_reading_clamps_to_the_redstone_channel() {
        // No play is upstream's -1 and has no redstone level; a note is the
        // integer aspect the writer clamps to 0..15.
        assert_eq!(audio_redstone_level(-1), 0);
        assert_eq!(audio_redstone_level(0), 0);
        assert_eq!(audio_redstone_level(12), 12);
        assert_eq!(audio_redstone_level(24), 15);
    }

    #[test]
    fn an_audio_writer_is_a_known_part() {
        // The Audio Writer is the write half of the Audio family: a part on a
        // cable face, saved in the cable's block entity like the Audio Reader
        // (the same state census).
        assert_eq!(Part::from_name("audio_writer"), Some(Part::AudioWriter));
        assert_eq!(Part::AudioWriter.name(), "audio_writer");
        assert!(Part::AudioWriter.saved_in_block_entity());
        let parts = PartSlots::new().with(4, Part::AudioWriter);
        assert_eq!(parts.get(4), Some(Part::AudioWriter));
        assert_eq!(parts.audio_writer_faces().collect::<Vec<_>>(), vec![4]);
        assert!(parts.has_part());
        // It plays a note, it does not emit redstone: not the redstone writer.
        assert!(!parts.has_writer());
    }

    #[test]
    fn an_audio_writer_writes_only_the_note_blocks_note_range() {
        // Upstream's PROP_SET posts and plays only a note in 0..=24 (the note
        // block's own note property); anything else writes nothing.
        assert_eq!(audio_writable(-1), None);
        assert_eq!(audio_writable(0), Some(0));
        assert_eq!(audio_writable(24), Some(24));
        assert_eq!(audio_writable(25), None);
    }

    #[test]
    fn an_audio_writer_plays_the_note_blocks_pitch() {
        // Upstream's pitch: 2^((note - 12) / 12), so note 12 is the sample's own
        // pitch, 0 an octave down and 24 an octave up.
        assert!((audio_pitch(12) - 1.0).abs() < 1e-6);
        assert!((audio_pitch(0) - 0.5).abs() < 1e-6);
        assert!((audio_pitch(24) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn an_audio_writer_names_the_note_block_sound() {
        // The sound is the note block's own `triggerEvent` mapping: the plain
        // instrument sound, the imitate sounds for mob heads, and none for a
        // custom head (its sound comes from the skull above it).
        let harp = AudioAspect::from_name("harp").expect("harp is an instrument");
        let zombie = AudioAspect::from_name("zombie").expect("zombie is an instrument");
        let dragon = AudioAspect::from_name("dragon").expect("dragon is an instrument");
        let custom = AudioAspect::from_name("custom_head").expect("custom_head is an instrument");
        assert_eq!(
            audio_note_sound(harp).as_deref(),
            Some("minecraft:block.note_block.harp")
        );
        assert_eq!(
            audio_note_sound(zombie).as_deref(),
            Some("minecraft:block.note_block.imitate.zombie")
        );
        assert_eq!(
            audio_note_sound(dragon).as_deref(),
            Some("minecraft:block.note_block.imitate.ender_dragon")
        );
        assert_eq!(audio_note_sound(custom), None);
    }

    #[test]
    fn an_audio_writer_records_the_play_it_makes() {
        // Upstream constructs a NoteBlockEvent.Play at its target for the
        // aspect's instrument and its receiver records it; the port records the
        // same play in the Audio Reader's memory.
        let harp = AudioAspect::from_name("harp").expect("harp is an instrument");
        assert_eq!(
            audio_written_play(harp, [1, 2, 3], 7),
            Some(NotePlay {
                instrument: harp.index(),
                pos: [1, 2, 3],
                note: 7,
            })
        );
        assert_eq!(audio_written_play(harp, [1, 2, 3], 25), None);
    }

    #[test]
    fn an_audio_writer_selects_the_sound_aspect() {
        // Upstream registers write.string.audio.sound on the Audio Writer
        // beside the instrument aspects: the saved aspect name selects it, and
        // the reader's instrument type never accepts it (it is the writer's).
        assert_eq!(
            AudioWriterAspect::from_name("sound"),
            Some(AudioWriterAspect::Sound)
        );
        let harp = AudioAspect::from_name("harp").expect("harp is an instrument");
        assert_eq!(
            AudioWriterAspect::from_name("harp"),
            Some(AudioWriterAspect::Instrument(harp))
        );
        assert_eq!(AudioWriterAspect::from_name("theremin"), None);
        assert_eq!(AudioWriterAspect::Sound.name(), "sound");
        assert_eq!(AudioWriterAspect::DEFAULT.name(), "harp");
        assert_eq!(AudioAspect::from_name("sound"), None);
    }

    #[test]
    fn a_sound_aspect_reads_only_a_string_input() {
        // Upstream's sound aspect takes a string value: the sound id.
        let bell = TypedValue::String("minecraft:block.note_block.bell".to_owned());
        assert_eq!(
            audio_sound_from_input(&bell),
            Some("minecraft:block.note_block.bell")
        );
        assert_eq!(audio_sound_from_input(&TypedValue::Integer(7)), None);
        assert_eq!(
            audio_sound_from_input(&TypedValue::String(String::new())),
            None
        );
    }

    #[test]
    fn a_sound_play_records_its_instruments_note() {
        // The sound id names the instrument the Audio Reader matches, and the
        // play is at the sample's own pitch (note 12, 2^((12-12)/12) = 1.0).
        let bell = AudioAspect::from_name("bell").expect("bell is an instrument");
        let zombie = AudioAspect::from_name("zombie").expect("zombie is an instrument");
        assert_eq!(
            audio_written_sound("minecraft:block.note_block.bell", [1, 2, 3]),
            Some(NotePlay {
                instrument: bell.index(),
                pos: [1, 2, 3],
                note: 12,
            })
        );
        assert_eq!(
            audio_written_sound("minecraft:block.note_block.imitate.zombie", [1, 2, 3]),
            Some(NotePlay {
                instrument: zombie.index(),
                pos: [1, 2, 3],
                note: 12,
            })
        );
        // A sound no note-block instrument names is played but not readable.
        assert_eq!(
            audio_written_sound("minecraft:entity.cow.moo", [1, 2, 3]),
            None
        );
        assert_eq!(
            audio_written_sound("block.note_block.bell", [1, 2, 3]),
            None
        );
    }

    #[test]
    fn a_sound_reads_back_as_the_bell_play() {
        let bell = AudioAspect::from_name("bell").expect("bell is an instrument");
        let harp = AudioAspect::from_name("harp").expect("harp is an instrument");
        let play = audio_written_sound("minecraft:block.note_block.bell", [0, 0, 0])
            .expect("a bell sound is a play");
        assert_eq!(audio_reading(bell, &[play], [0, 0, 0]), 12);
        assert_eq!(audio_reading(harp, &[play], [0, 0, 0]), -1);
    }

    #[test]
    fn the_network_aspects_round_trip_their_names() {
        // Aspects.Read.Network registers elementcount (the network's element
        // count), applicable, the energy aspects, value and variablebyid; the
        // element count is the one this port's cable-only network answers.
        assert_eq!(
            NetworkAspect::from_name("cables"),
            Some(NetworkAspect::Cables)
        );
        // Upstream's own name for the same read is accepted.
        assert_eq!(
            NetworkAspect::from_name("elementcount"),
            Some(NetworkAspect::Cables)
        );
        assert_eq!(NetworkAspect::Cables.name(), "cables");
        for aspect in NetworkAspect::ALL {
            assert_eq!(NetworkAspect::from_name(aspect.name()), Some(aspect));
        }
        // Aspects this port's network cannot answer are refused by name.
        assert_eq!(NetworkAspect::from_name("energy"), None);
        assert_eq!(NetworkAspect::from_name("applicable"), None);
        assert_eq!(NetworkAspect::from_name("none"), None);
    }

    #[test]
    fn a_network_reading_is_the_connected_cable_count() {
        // Upstream's elementcount is network.getElements().size(); in this port
        // a cable is the only network element, so the connected cable count is
        // the exact reading, not a clamp.
        assert_eq!(network_reading(NetworkAspect::Cables, 0), 0);
        assert_eq!(network_reading(NetworkAspect::Cables, 6), 6);
        assert_eq!(network_reading(NetworkAspect::Cables, 1024), 1024);
    }

    #[test]
    fn a_network_reading_clamps_to_the_redstone_channel() {
        // The integer aspect through the writer's 0..15 clamp.
        assert_eq!(network_redstone_level(0), 0);
        assert_eq!(network_redstone_level(6), 6);
        assert_eq!(network_redstone_level(15), 15);
        assert_eq!(network_redstone_level(16), 15);
        assert_eq!(network_redstone_level(1024), 15);
    }

    #[test]
    fn the_network_reader_face_is_found() {
        // The part is saved in the cable's block entity, but it is still one
        // part per face: the slots list it like the other readers.
        let parts = PartSlots::new().with(5, Part::NetworkReader);
        assert_eq!(parts.get(5), Some(Part::NetworkReader));
        assert_eq!(parts.network_reader_faces().collect::<Vec<_>>(), vec![5]);
        assert_eq!(Part::from_name("network_reader"), Some(Part::NetworkReader));
        assert_eq!(Part::NetworkReader.name(), "network_reader");
        assert!(parts.has_part());
        assert!(!parts.has_writer());
    }

    #[test]
    fn an_effect_writer_is_a_known_part() {
        // The Effect Writer is a part on a cable face; it is saved in the
        // cable's block entity like the other extra parts (the same state
        // census), and it is a writer, not a reader.
        assert_eq!(Part::from_name("effect_writer"), Some(Part::EffectWriter));
        assert_eq!(Part::EffectWriter.name(), "effect_writer");
        assert!(Part::EffectWriter.saved_in_block_entity());
        let parts = PartSlots::new().with(2, Part::EffectWriter);
        assert_eq!(parts.get(2), Some(Part::EffectWriter));
        assert_eq!(parts.effect_writer_faces().collect::<Vec<_>>(), vec![2]);
        assert!(parts.has_part());
        // The effect writer emits no redstone: it is not the redstone writer.
        assert!(!parts.has_writer());
    }

    #[test]
    fn the_effect_aspects_round_trip_their_names() {
        // Upstream's effect writer binds one aspect per particle. This port's
        // slice carries the potion-effect reading of that family, starting
        // with `speed`; every other name is refused.
        assert_eq!(EffectAspect::from_name("speed"), Some(EffectAspect::Speed));
        assert_eq!(EffectAspect::Speed.name(), "speed");
        assert_eq!(EffectAspect::Speed.effect_id(), "minecraft:speed");
        for aspect in EffectAspect::ALL {
            assert_eq!(EffectAspect::from_name(aspect.name()), Some(aspect));
        }
        assert_eq!(EffectAspect::from_name("slowness"), None);
        assert_eq!(EffectAspect::from_name("none"), None);
    }

    #[test]
    fn the_effect_duration_grows_with_the_channel() {
        // Channel 0 is the differential's absent side: nothing is applied.
        // Each redstone level is ten seconds (200 ticks) of the effect.
        assert_eq!(effect_duration(0), None);
        assert_eq!(effect_duration(1), Some(200));
        assert_eq!(effect_duration(7), Some(1400));
        assert_eq!(effect_duration(15), Some(3000));
    }

    #[test]
    fn an_inventory_writer_is_a_known_part() {
        // The Inventory Writer is the write half of the inventory family: a
        // part on a cable face, saved in the cable's block entity like the
        // other extra parts (the same state census), and not a redstone
        // writer.
        assert_eq!(
            Part::from_name("inventory_writer"),
            Some(Part::InventoryWriter)
        );
        assert_eq!(Part::InventoryWriter.name(), "inventory_writer");
        assert!(Part::InventoryWriter.saved_in_block_entity());
        let parts = PartSlots::new().with(5, Part::InventoryWriter);
        assert_eq!(parts.get(5), Some(Part::InventoryWriter));
        let faces = parts.inventory_writer_faces().collect::<Vec<_>>();
        assert_eq!(faces, vec![5]);
        assert!(parts.has_part());
        assert!(!parts.has_writer());
        assert_eq!(parts.inventory_reader_faces().count(), 0);
    }

    #[test]
    fn the_inventory_writer_inserts_the_shortfall() {
        // The writer keeps its container at the channel's count: it inserts
        // the difference to what the container holds, nothing at or above it
        // (channel 0 writes nothing - the differential's empty side).
        assert_eq!(inventory_insert_amount(0, 0), 0);
        assert_eq!(inventory_insert_amount(0, 3), 0);
        assert_eq!(inventory_insert_amount(3, 0), 3);
        assert_eq!(inventory_insert_amount(3, 1), 2);
        assert_eq!(inventory_insert_amount(3, 3), 0);
        assert_eq!(inventory_insert_amount(3, 5), 0);
        assert_eq!(inventory_insert_amount(15, 14), 1);
        assert_eq!(inventory_insert_amount(15, 0), 15);
    }

    #[test]
    fn the_inventory_writer_extracts_the_channel_count() {
        // The extract half of the writer: it pulls the channel's count out of
        // the container, capped by what the container holds (channel 0 pulls
        // nothing - the differential's empty side).
        assert_eq!(inventory_extract_amount(0, 5), 0);
        assert_eq!(inventory_extract_amount(2, 5), 2);
        assert_eq!(inventory_extract_amount(2, 1), 1);
        assert_eq!(inventory_extract_amount(15, 20), 15);
        assert_eq!(inventory_extract_amount(15, 0), 0);
    }

    #[test]
    fn the_inventory_writer_extracts_from_an_addressed_slot() {
        // The slot-addressed half of the extract: the pin's indexed
        // `extract` takes from one slot, so the pull is the channel's count
        // capped by what that slot holds (channel 0 pulls nothing).
        assert_eq!(inventory_extract_slot_amount(0, 4), 0);
        assert_eq!(inventory_extract_slot_amount(2, 4), 2);
        assert_eq!(inventory_extract_slot_amount(2, 1), 1);
        assert_eq!(inventory_extract_slot_amount(15, 20), 15);
        assert_eq!(inventory_extract_slot_amount(15, 0), 0);
        for channel in 0..=15u8 {
            for present in [0u32, 1, 7, 64] {
                assert_eq!(
                    inventory_extract_slot_amount(channel, present),
                    inventory_extract_amount(channel, present),
                );
            }
        }
    }

    #[test]
    fn the_inventory_writer_inserts_into_an_addressed_slot() {
        // The slot-addressed half of the insert: the pin's indexed `insert`
        // puts the channel's shortfall into one slot, so the amount is the
        // channel's count minus what that slot holds (channel 0 writes
        // nothing - the differential's empty side).
        assert_eq!(inventory_insert_slot_amount(0, 0), 0);
        assert_eq!(inventory_insert_slot_amount(0, 3), 0);
        assert_eq!(inventory_insert_slot_amount(3, 0), 3);
        assert_eq!(inventory_insert_slot_amount(3, 1), 2);
        assert_eq!(inventory_insert_slot_amount(3, 5), 0);
        assert_eq!(inventory_insert_slot_amount(15, 14), 1);
        for channel in 0..=15u8 {
            for present in [0u32, 1, 7, 64] {
                assert_eq!(
                    inventory_insert_slot_amount(channel, present),
                    inventory_insert_amount(channel, present),
                );
            }
        }
    }

    #[test]
    fn a_saved_inventory_slot_addresses_one_slot_or_the_whole_handler() {
        // Absent means the whole handler (`extract_any`, the slice 44 rule);
        // a saved index addresses exactly that slot of the handler.
        assert_eq!(inventory_slot(None), None);
        assert_eq!(inventory_slot(Some(0)), Some(0));
        assert_eq!(inventory_slot(Some(1)), Some(1));
        assert_eq!(inventory_slot(Some(127)), Some(127));
    }

    #[test]
    fn the_inventory_extract_readout_saturates_at_a_byte() {
        // The pulled count is saved as a byte: exact in the channel's range
        // and saturated above it.
        assert_eq!(inventory_extract_readout(0), 0);
        assert_eq!(inventory_extract_readout(2), 2);
        assert_eq!(inventory_extract_readout(255), 255);
        assert_eq!(inventory_extract_readout(256), u8::MAX);
        assert_eq!(inventory_extract_readout(u32::MAX), u8::MAX);
    }

    #[test]
    fn an_inventory_direction_round_trips_its_names() {
        // The writer's direction is its saved aspect: `insert` (what a placed
        // part reads) or `extract`; every other name is refused.
        assert_eq!(
            InventoryDirection::from_name("insert"),
            Some(InventoryDirection::Insert)
        );
        assert_eq!(
            InventoryDirection::from_name("extract"),
            Some(InventoryDirection::Extract)
        );
        assert_eq!(InventoryDirection::Insert.name(), "insert");
        assert_eq!(InventoryDirection::Extract.name(), "extract");
        for direction in InventoryDirection::ALL {
            assert_eq!(
                InventoryDirection::from_name(direction.name()),
                Some(direction)
            );
        }
        assert_eq!(InventoryDirection::from_name("pull"), None);
        assert_eq!(InventoryDirection::from_name("none"), None);
    }

    #[test]
    fn an_extra_dimensional_reader_is_a_known_saved_part() {
        // Slice 60: the jar's part item is placed on a cable face and kept in
        // the cable's saved compound like the other extra readers (the state
        // census in notes.md).
        assert_eq!(
            Part::from_name("extradimensional_reader"),
            Some(Part::ExtraDimensionalReader)
        );
        assert_eq!(
            Part::ExtraDimensionalReader.name(),
            "extradimensional_reader"
        );
        assert!(Part::ExtraDimensionalReader.saved_in_block_entity());
        let parts = PartSlots::new().with(5, Part::ExtraDimensionalReader);
        assert_eq!(parts.get(5), Some(Part::ExtraDimensionalReader));
        assert_eq!(
            parts.extra_dimensional_reader_faces().collect::<Vec<_>>(),
            vec![5]
        );
    }

    #[test]
    fn an_extra_dimensional_reader_selects_the_playercount_and_tps_aspects() {
        // `read.integer.extradimensional.playercount` and
        // `read.double.extradimensional.tps` are the two aspects this slice
        // carries; every other name is refused.
        assert_eq!(
            ExtraDimensionalAspect::from_name("playercount"),
            Some(ExtraDimensionalAspect::PlayerCount)
        );
        assert_eq!(ExtraDimensionalAspect::PlayerCount.name(), "playercount");
        assert_eq!(
            ExtraDimensionalAspect::from_name("tps"),
            Some(ExtraDimensionalAspect::Tps)
        );
        assert_eq!(ExtraDimensionalAspect::Tps.name(), "tps");
        for aspect in ExtraDimensionalAspect::ALL {
            assert_eq!(
                ExtraDimensionalAspect::from_name(aspect.name()),
                Some(aspect)
            );
        }
        assert_eq!(ExtraDimensionalAspect::from_name("ticktime"), None);
        assert_eq!(ExtraDimensionalAspect::from_name("random"), None);
        assert_eq!(ExtraDimensionalAspect::from_name("none"), None);
    }

    #[test]
    fn a_playercount_reading_is_the_exact_server_count_and_clamps_on_the_wire() {
        assert_eq!(
            extra_dimensional_reading(ExtraDimensionalAspect::PlayerCount, 1),
            1
        );
        assert_eq!(
            extra_dimensional_reading(ExtraDimensionalAspect::PlayerCount, 17),
            17
        );
        assert_eq!(extra_dimensional_redstone_level(1), 1);
        assert_eq!(extra_dimensional_redstone_level(15), 15);
        assert_eq!(extra_dimensional_redstone_level(17), 15);
    }

    #[test]
    fn tps_is_the_lower_of_the_tick_rate_and_a_thousand_over_mspt() {
        // The server keeps up its configured rate while a tick is faster than
        // the rate allows (20 TPS at 50 mspt or less), and falls to 1000/mspt
        // when ticks take longer; no tick recorded yet leaves the rate.
        assert_eq!(extra_dimensional_tps(20.0, 50.0), 20.0);
        assert_eq!(extra_dimensional_tps(20.0, 25.0), 20.0);
        assert_eq!(extra_dimensional_tps(20.0, 100.0), 10.0);
        assert_eq!(extra_dimensional_tps(30.0, 25.0), 30.0);
        assert_eq!(extra_dimensional_tps(20.0, 0.0), 20.0);
        assert_eq!(extra_dimensional_tps(20.0, 40.0), 20.0);
    }

    #[test]
    fn a_tps_reading_is_a_double_with_no_channel_level() {
        let tps = extra_dimensional_tps(20.0, 100.0);
        let value = TypedValue::Double(tps.to_bits());
        assert_eq!(value.exact_string(), "double:10");
        assert_eq!(value.redstone_level(), 0);
        assert_eq!(extra_dimensional_reading(ExtraDimensionalAspect::Tps, 1), 0);
        assert_eq!(
            extra_dimensional_redstone_level(extra_dimensional_reading(
                ExtraDimensionalAspect::Tps,
                1
            )),
            0
        );
    }
}
