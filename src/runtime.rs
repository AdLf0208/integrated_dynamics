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
        }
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

    /// The faces carrying a world reader, in face order.
    pub fn world_reader_faces(&self) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, part)| **part == Part::WorldReader)
            .map(|(face, _)| face)
    }
}

/// A World Reader aspect: the part of upstream's `Aspects.Read.World` whose value
/// fits the network's redstone channel (a boolean as 0/15, the light level as
/// 0..15). The eight aspects that carry an arbitrary integer, a long, a double, a
/// string or a list (`raincountdown`, `ticktime`, `daytime`, `tps`, `time`,
/// `totaltime`, `name`, `players`) need the variable system's typed values.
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
}

impl WorldAspect {
    /// Every aspect this slice carries, in the order `info` lists them.
    pub const ALL: [WorldAspect; 6] = [
        WorldAspect::Light,
        WorldAspect::WeatherClear,
        WorldAspect::WeatherRaining,
        WorldAspect::WeatherThunder,
        WorldAspect::IsDay,
        WorldAspect::IsNight,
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
}

/// A redstone level for a boolean reading: 15 for true, 0 for false, which is
/// upstream's boolean-to-redstone conversion when a boolean feeds a writer.
const BOOLEAN_LEVEL: u8 = 15;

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
}

impl MachineAspect {
    /// Every aspect this slice carries, in the order `info` lists them.
    pub const ALL: [MachineAspect; 6] = [
        MachineAspect::Amount,
        MachineAspect::Capacity,
        MachineAspect::IsFull,
        MachineAspect::IsEmpty,
        MachineAspect::IsNonEmpty,
        MachineAspect::FillRatio,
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
    }
}

/// The redstone level an exact energy reading gives a cable network: the
/// amount clamped to 0..15, as upstream's integer-to-redstone conversion reads
/// through vanilla's signal (the exact amount stays the readout).
pub fn machine_redstone_level(amount: u64) -> u8 {
    amount.min(15) as u8
}

/// The crystalized menril block's id (upstream
/// `BlockCrystalizedMenrilBlockConfig`, strength 1.5, snow sound).
pub const CRYSTALIZED_MENRIL_BLOCK_ID: &str = "integrateddynamics:crystalized_menril_block";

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
/// value layer (its integer, boolean and long value types) that this slice
/// carries. The value itself is stored exact (an integer of 42 stays 42, a long
/// of 3000000000 stays 3000000000); only the redstone level a cable network
/// reads from it clamps to 0..15, as upstream's writer conversion does. Every
/// other value type (string, list, double, NBT, operators, item/fluid stacks)
/// stays `blocked(typed-value: value-types)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypedValue {
    /// An exact integer value.
    Integer(i64),
    /// An exact boolean value.
    Boolean(bool),
    /// An exact long value: a signed 64-bit integer (upstream's Java `long`,
    /// `Long.parseLong`/`LongTag`), distinct from the integer type above.
    Long(i64),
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
            _ => None,
        }
    }

    /// The saved type name of this value (`integer`, `boolean` or `long`).
    pub fn type_name(self) -> &'static str {
        match self {
            TypedValue::Integer(_) => "integer",
            TypedValue::Boolean(_) => "boolean",
            TypedValue::Long(_) => "long",
        }
    }

    /// The exact readout of this value, `integer:42`, `boolean:true` or
    /// `long:3000000000`: the string the store reports, so a reader can compare
    /// the stored typed value itself, not only the redstone level it produces.
    pub fn exact_string(self) -> String {
        match self {
            TypedValue::Integer(value) => format!("integer:{value}"),
            TypedValue::Boolean(value) => format!("boolean:{value}"),
            TypedValue::Long(value) => format!("long:{value}"),
        }
    }

    /// The redstone level this value gives a cable network: an integer or long
    /// clamped to 0..15, a boolean as 15/0 (upstream's boolean-to-redstone rule).
    pub fn redstone_level(self) -> u8 {
        match self {
            TypedValue::Integer(value) | TypedValue::Long(value) => value.clamp(0, 15) as u8,
            TypedValue::Boolean(true) => BOOLEAN_LEVEL,
            TypedValue::Boolean(false) => 0,
        }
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
    fn the_six_world_aspects_round_trip_their_names() {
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
                "isnight"
            ]
        );
        for aspect in WorldAspect::ALL {
            assert_eq!(WorldAspect::from_name(aspect.name()), Some(aspect));
        }
        // The aspects that need the typed value layer do not parse here.
        assert_eq!(WorldAspect::from_name("players"), None);
        assert_eq!(WorldAspect::from_name("none"), None);
    }

    #[test]
    fn a_world_reading_is_the_aspects_redstone_level() {
        let rainy_night = WorldView {
            light: 9,
            raining: true,
            thundering: false,
            day: false,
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
        assert_eq!(TypedValue::parse("string", "hello"), None);
        assert_eq!(TypedValue::parse("list", "1"), None);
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
        assert_eq!(MachineAspect::from_name("caninsert"), None);
        assert_eq!(MachineAspect::from_name("canextract"), None);
        assert_eq!(MachineAspect::from_name("applicable"), None);
        assert_eq!(MachineAspect::from_name("none"), None);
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
}
