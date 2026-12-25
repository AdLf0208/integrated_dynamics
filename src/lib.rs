//! Integrated Dynamics for Horizon: a Logic Cable network whose parts carry a
//! redstone channel.
//!
//! Upstream a Logic Cable is a multipart block entity: each of its six faces can
//! hold one part, and every part's aspect reads or writes a value on the network.
//! This slice keeps the six parts as the cable's `part_<face>` state properties
//! (so the model can show them and they persist without a block-entity write),
//! keeps the network channel value in the cable's saved compound, and after the
//! level's tick recomputes every connected network from the cables that ticked
//! this tick: the channel is the strongest reader input (a Redstone Reader's
//! signal or a World Reader's light/weather/day aspect), and every Redstone
//! Writer on the network emits it from its own face.
//!
//! The rules live in [`runtime`], which has no game access and is unit-tested on
//! its own. This file is the one `impl Hooks` plus the cable's part slots; the game
//! calls them only for the cable block, and each is a thin call into [`support`].
pub mod runtime;
mod support;

use std::sync::Arc;

use mod_api::{
    self, BlockChangedEvent, BlockDropsEvent, BlockEntityEvent, BlockEntityPart,
    BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, BlockSignalEvent, ChunkUnloadEvent,
    Flow, Hooks, Host, HostSide, IsSignalSourceEvent, ItemPart, LevelHost, LevelTickPostEvent,
    LevelUnloadEvent, NoteBlockPlayEvent, OnBlockPlacedByEvent, RegisterCommandsEvent, Registrar,
    RegistrationContext, RunModCommandEvent, ServerHost, UseItemOnEvent,
};

/// The Logic Cable block (and its item).
pub(crate) const CABLE: &str = "integrateddynamics:cable";

/// The Redstone Reader part item.
pub(crate) const READER: &str = "integrateddynamics:part_redstone_reader";

/// The Redstone Writer part item.
pub(crate) const WRITER: &str = "integrateddynamics:part_redstone_writer";

/// The World Reader part item.
pub(crate) const WORLD_READER: &str = "integrateddynamics:part_world_reader";

/// The Inventory Reader part item.
pub(crate) const INVENTORY_READER: &str = "integrateddynamics:part_inventory_reader";

/// The Fluid Reader part item.
pub(crate) const FLUID_READER: &str = "integrateddynamics:part_fluid_reader";

/// The Machine Reader part item.
pub(crate) const MACHINE_READER: &str = "integrateddynamics:part_machine_reader";

/// The Machine Writer part item.
pub(crate) const MACHINE_WRITER: &str = "integrateddynamics:part_machine_writer";

/// The Entity Reader part item.
pub(crate) const ENTITY_READER: &str = "integrateddynamics:part_entity_reader";

/// The Entity Writer part item.
pub(crate) const ENTITY_WRITER: &str = "integrateddynamics:part_entity_writer";

/// The Block Reader part item.
pub(crate) const BLOCK_READER: &str = "integrateddynamics:part_block_reader";

/// The Audio Reader part item.
pub(crate) const AUDIO_READER: &str = "integrateddynamics:part_audio_reader";

/// The Audio Writer part item.
pub(crate) const AUDIO_WRITER: &str = "integrateddynamics:part_audio_writer";

/// The Network Reader part item.
pub(crate) const NETWORK_READER: &str = "integrateddynamics:part_network_reader";

/// The Effect Writer part item.
pub(crate) const EFFECT_WRITER: &str = "integrateddynamics:part_effect_writer";

/// The Inventory Writer part item.
pub(crate) const INVENTORY_WRITER: &str = "integrateddynamics:part_inventory_writer";

/// The Extra-Dimensional Reader part item.
pub(crate) const EXTRA_DIMENSIONAL_READER: &str = "integrateddynamics:part_extradimensional_reader";

/// The Energy Battery block (and its item): the energy store a Machine
/// Reader faces.
pub(crate) const BATTERY: &str = "integrateddynamics:energy_battery";

/// The Coal Generator block (and its item): burns coal into its declared
/// buffer, another store a facing Machine Reader reads.
pub(crate) const GENERATOR: &str = "integrateddynamics:coal_generator";

/// The Squeezer block (and its item): squeezes a menril log into its
/// declared resin tank.
pub(crate) const SQUEEZER: &str = "integrateddynamics:squeezer";

/// The Menril Log block (and its item): the squeezer's input.
pub(crate) const MENRIL_LOG: &str = "integrateddynamics:menril_log";

/// The Menril Sapling block (and its item): grows the menril tree on a
/// random tick (slice 20).
pub(crate) const SAPLING: &str = "integrateddynamics:menril_sapling";

/// The Menril Leaves block (and its item): the grown tree's foliage.
pub(crate) const LEAVES: &str = "integrateddynamics:menril_leaves";

/// The Mechanical Squeezer block (and its item): squeezes logs with FE.
pub(crate) const MECHSQUEEZER: &str = "integrateddynamics:mechanical_squeezer";

/// The Mechanical Drying Basin block (and its item): powered fast drying.
pub(crate) const MECHBASIN: &str = "integrateddynamics:mechanical_drying_basin";

/// The Drying Basin block (and its item): dries resin into crystalized
/// menril.
pub(crate) const BASIN: &str = "integrateddynamics:drying_basin";

/// The Variable Store block (and its item): holds one typed value.
pub(crate) const STORE: &str = "integrateddynamics:variablestore";

/// The Variable Card item, clicked into a Variable Store.
pub(crate) const CARD: &str = "integrateddynamics:variable";

/// The one Part attached to the Logic Cable: its block behaviours (the signal it
/// gives, whether it is a source, the part items clicked onto a face) and its
/// block entity (the saved channel value and the tick that queues the network).
///
/// A moment that belongs to one block is a Part, not a global hook, so the game
/// asks into this type only for states of `integrateddynamics:cable`.
struct Cable;

#[mod_api::horizon_part]
impl BlockPart for Cable {
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        support::on_block_signal(level, event);
    }

    fn is_signal_source(&self, level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        support::on_is_signal_source(level, event);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<mod_api::InteractionResult> {
        support::on_use_item_on(host, event)
    }
}

/// The cable's block-entity Part (the saved channel value and the tick that queues its network).
struct CableEntity;

#[mod_api::horizon_part]
impl BlockPart for CableEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for CableEntity {
    fn block_entity(
        &self,
        level: mod_api::LevelSide,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<mod_api::Compound> {
        support::on_block_entity(level, event)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        // Every state of the cable holds a channel and re-evaluates its network.
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        support::on_block_entity_tick(host, event);
    }
}

/// The Variable Store's block Part: a Variable Card clicked onto it puts a
/// typed value into the store (the card-use moment belongs to this block).
struct Store;

#[mod_api::horizon_part]
impl BlockPart for Store {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<mod_api::InteractionResult> {
        support::on_store_use_item_on(host, event)
    }
}

/// The Variable Store's block-entity Part (its saved typed value). It does not
/// tick: a touching cable reads the store on the cable's own recompute.
struct StoreEntity;

#[mod_api::horizon_part]
impl BlockPart for StoreEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for StoreEntity {
    fn block_entity(
        &self,
        level: mod_api::LevelSide,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<mod_api::Compound> {
        support::on_store_block_entity(level, event)
    }
}

/// The Energy Battery's block-entity Part (its saved `energy` amount, the pin
/// buffer's storage). It ticks: each tick queues the battery, and the level
/// tick's end runs the auto-export that drains it into its neighbours under a
/// redstone signal (upstream's `Ticker`). A facing cable reads it through the
/// `ENERGY` capability.
struct BatteryEntity;

#[mod_api::horizon_part]
impl BlockPart for BatteryEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for BatteryEntity {
    fn block_entity(
        &self,
        level: mod_api::LevelSide,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<mod_api::Compound> {
        support::on_battery_block_entity(level, event)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        support::on_battery_block_entity_tick(host, event);
    }
}

/// The Energy Battery's item Part: a battery placed from an item keeps the
/// charge the item carried, clamped to the declared buffer.
struct BatteryItemPart;

#[mod_api::horizon_part]
impl ItemPart for BatteryItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        support::on_battery_placed_by(host, event);
    }
}

/// The Coal Generator's block Part: clicking it with coal puts the coal in
/// its fuel slot (upstream's fuel-only GUI slot is gap 3).
struct Generator;

#[mod_api::horizon_part]
impl BlockPart for Generator {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<mod_api::InteractionResult> {
        support::on_generator_use_item_on(host, event)
    }
}

/// The Coal Generator's block-entity Part (its saved buffer, fuel slot and
/// burn progress). It ticks: each tick queues the generator, and the level
/// tick's end runs the burn where the block entity is back in the world.
struct GeneratorEntity;

#[mod_api::horizon_part]
impl BlockPart for GeneratorEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for GeneratorEntity {
    fn block_entity(
        &self,
        level: mod_api::LevelSide,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<mod_api::Compound> {
        support::on_generator_block_entity(level, event)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        support::on_generator_block_entity_tick(host, event);
    }
}

/// The Squeezer's block Part: clicking it with a menril log squeezes the
/// log into its tank (upstream's dropped-item path is the recorded gap).
struct Squeezer;

#[mod_api::horizon_part]
impl BlockPart for Squeezer {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<mod_api::InteractionResult> {
        support::on_squeezer_use_item_on(host, event)
    }
}

/// The Squeezer's block-entity Part (its saved resin tank). It does not
/// tick: squeezing is instant on the action, and a facing cable reads the
/// tank through the `FLUIDS` capability.
struct SqueezerEntity;

#[mod_api::horizon_part]
impl BlockPart for SqueezerEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for SqueezerEntity {
    fn block_entity(
        &self,
        level: mod_api::LevelSide,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<mod_api::Compound> {
        support::on_squeezer_block_entity(level, event)
    }
}

/// The Drying Basin's block-entity Part (its saved resin tank, progress and
/// output). It ticks: each tick queues the basin, and the level tick's end
/// runs the drying where the block entity is back in the world.
struct BasinEntity;

#[mod_api::horizon_part]
impl BlockPart for BasinEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for BasinEntity {
    fn block_entity(
        &self,
        level: mod_api::LevelSide,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<mod_api::Compound> {
        support::on_basin_block_entity(level, event)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        support::on_basin_block_entity_tick(host, event);
    }
}

/// The Mechanical Squeezer's block-entity Part (its saved energy buffer,
/// resin tank, progress, input and output). It ticks like the generator's.
struct MechSqueezerEntity;

#[mod_api::horizon_part]
impl BlockPart for MechSqueezerEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for MechSqueezerEntity {
    fn block_entity(
        &self,
        level: mod_api::LevelSide,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<mod_api::Compound> {
        support::on_mech_squeezer_block_entity(level, event)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        support::on_mech_block_entity_tick(host, event);
    }
}

/// The Mechanical Drying Basin's block-entity Part (its saved energy
/// buffer, resin tank, progress and output).
struct MechBasinEntity;

#[mod_api::horizon_part]
impl BlockPart for MechBasinEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for MechBasinEntity {
    fn block_entity(
        &self,
        level: mod_api::LevelSide,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<mod_api::Compound> {
        support::on_mech_basin_block_entity(level, event)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        support::on_mech_block_entity_tick(host, event);
    }
}

/// The Menril Sapling's block Part: its random tick advances the stage
/// and then grows the minimum menril tree (slice 20). The Part owns the
/// behaviour, so the oak-sapling template's own growth never runs.
struct Sapling;

#[mod_api::horizon_part]
impl BlockPart for Sapling {
    fn random_tick(
        &self,
        level: &mut dyn mod_api::LevelWriteHost,
        event: &mut mod_api::RandomTickEvent,
    ) -> Flow {
        support::on_sapling_random_tick(level, event)
    }
}

/// The mod itself holds nothing: the cable's cross-call state is in `support`,
/// because a Part is a separate object the `Hooks` instance cannot reach.
#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Attach the cable's Part to `integrateddynamics:cable` and declare the
    /// block entity type that Part owns.
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let cable = r.block_key(CABLE);
        r.attach_block_part(cable, "cable", Arc::new(Cable));
        let kind = r.declare_block_entity_type("cable", vec![CABLE.to_owned()]);
        // A separate type from the block Part: the engine refuses one part type attached to a
        // block id twice, and a block-entity part registers against its block.
        if let Err(error) = r.attach_block_entity_part(&kind, "cable_entity", Arc::new(CableEntity))
        {
            support::warn_refused(error);
        }
        let store = r.block_key(STORE);
        r.attach_block_part(store, "variablestore", Arc::new(Store));
        let store_kind = r.declare_block_entity_type("variablestore", vec![STORE.to_owned()]);
        if let Err(error) =
            r.attach_block_entity_part(&store_kind, "variablestore_entity", Arc::new(StoreEntity))
        {
            support::warn_refused(error);
        }
        let battery = r.block_key(BATTERY);
        let battery_kind = r.declare_block_entity_type("energybattery", vec![BATTERY.to_owned()]);
        if let Err(error) = r.attach_block_entity_part(
            &battery_kind,
            "energybattery_entity",
            Arc::new(BatteryEntity),
        ) {
            support::warn_refused(error);
        }
        // The declared energy buffer the Machine Reader reads through the pin's
        // ENERGY capability (`support::battery_buffer`).
        support::declare_battery_energy(r, &battery);
        // The battery item carries a broken battery's charge (`block_drops`)
        // and puts it back when placed (`on_block_placed_by`).
        let battery_item = r.item_key(BATTERY);
        support::remember_battery_item(battery_item);
        r.item_part(battery_item, BatteryItemPart);
        let generator = r.block_key(GENERATOR);
        r.attach_block_part(generator, "coalgenerator", Arc::new(Generator));
        let generator_kind =
            r.declare_block_entity_type("coalgenerator", vec![GENERATOR.to_owned()]);
        if let Err(error) = r.attach_block_entity_part(
            &generator_kind,
            "coalgenerator_entity",
            Arc::new(GeneratorEntity),
        ) {
            support::warn_refused(error);
        }
        // The declared buffer the Machine Reader reads the generated FE
        // through (`support::declare_generator_energy`).
        support::declare_generator_energy(r, &generator);
        let squeezer = r.block_key(SQUEEZER);
        r.attach_block_part(squeezer, "squeezer", Arc::new(Squeezer));
        let squeezer_kind = r.declare_block_entity_type("squeezer", vec![SQUEEZER.to_owned()]);
        if let Err(error) =
            r.attach_block_entity_part(&squeezer_kind, "squeezer_entity", Arc::new(SqueezerEntity))
        {
            support::warn_refused(error);
        }
        // The declared resin tank the Fluid Reader reads through the pin's
        // FLUIDS capability (`support::declare_squeezer_fluids`), and the
        // tank-only resin fluid itself: without the declaration the pin
        // cannot resolve the fluid id its tank handler reads by.
        support::declare_squeezer_fluids(r, &squeezer);
        let _ = r.declare_fluid("menril_resin");
        let _ = r.declare_fluid("liquid_chorus");
        let basin = r.block_key(BASIN);
        let basin_kind = r.declare_block_entity_type("dryingbasin", vec![BASIN.to_owned()]);
        if let Err(error) =
            r.attach_block_entity_part(&basin_kind, "dryingbasin_entity", Arc::new(BasinEntity))
        {
            support::warn_refused(error);
        }
        // The declared resin tank the recipe drains at completion
        // (`support::declare_basin_fluids`).
        support::declare_basin_fluids(r, &basin);
        let mechsqueezer = r.block_key(MECHSQUEEZER);
        let mechsqueezer_kind =
            r.declare_block_entity_type("mechanicalsqueezer", vec![MECHSQUEEZER.to_owned()]);
        if let Err(error) = r.attach_block_entity_part(
            &mechsqueezer_kind,
            "mechanicalsqueezer_entity",
            Arc::new(MechSqueezerEntity),
        ) {
            support::warn_refused(error);
        }
        support::declare_mech_squeezer_fluids(r, &mechsqueezer);
        support::declare_mech_energy(r, &mechsqueezer);
        let mechbasin = r.block_key(MECHBASIN);
        let mechbasin_kind =
            r.declare_block_entity_type("mechanicaldryingbasin", vec![MECHBASIN.to_owned()]);
        if let Err(error) = r.attach_block_entity_part(
            &mechbasin_kind,
            "mechanicaldryingbasin_entity",
            Arc::new(MechBasinEntity),
        ) {
            support::warn_refused(error);
        }
        support::declare_mech_basin_fluids(r, &mechbasin);
        support::declare_mech_energy(r, &mechbasin);
        let sapling = r.block_key(SAPLING);
        r.attach_block_part(sapling, "menrilsapling", Arc::new(Sapling));
    }

    /// A note block played: the Audio Reader aspects read the newest play of
    /// their instrument from the remembered events.
    fn note_block_play(&self, _level: &dyn LevelHost, event: &mut NoteBlockPlayEvent<'_>) -> Flow {
        support::on_note_block_play(event);
        Flow::Continue
    }

    /// A block broke and its loot is about to spawn: an Energy Battery's drop
    /// keeps the battery's charge on its item (upstream's
    /// `copy_energy_battery_data` loot function).
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        support::on_block_drops(level, event)
    }

    /// After a level's tick: recompute every cable network that ticked in this
    /// level, on the server.
    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            support::on_level_tick_post(host, event.level);
        }
    }

    /// An entity joined the level: the item frame registry the Entity Reader
    /// reads (the pin's entity query does not list hanging entities).
    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::EntityJoinLevelEvent<'_>,
    ) -> Flow {
        support::on_entity_join_level(host, event)
    }

    /// A cable was replaced: its cached channel value goes with it (the map used to keep every
    /// ticked position until the level unloaded).
    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        support::on_block_changed(level, event);
    }

    /// A chunk unloaded: cables in it are no longer in service, so their cached values go too.
    fn chunk_unload(&self, _host: &mut dyn ServerHost, event: &mut ChunkUnloadEvent<'_>) {
        support::on_chunk_unload(event.dimension, event.chunk);
    }

    /// A level closed: forget what was kept for it.
    fn level_unload(&self, _host: &mut dyn ServerHost, event: &mut LevelUnloadEvent<'_>) {
        support::on_level_unload(event.dimension);
    }

    /// `/integrateddynamics info|part|probe` (the harness readout and the path
    /// a click cannot reach).
    fn register_commands(&self, host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        support::on_register_commands(host, event);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        support::on_run_mod_command(host, event)
    }
}
