//! The `living_heal_v3` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `living_heal` with a read-only live view of the entity: `living` reads its current health,
    /// absorption, effects and attributes. Mods may change the amount or cancel. It runs after
    /// every `living_heal` listener and starts from their amount and cancellation.
    /// Implement just one of the two methods unless you want both callbacks.
    /// Named injections for `living_heal_v3` request `hook_version = 3`.
    #[hook(
        side = "both",
        contract = "cancel",
        out = "cancel",
        context = "loop",
        neoforge = "LivingHealEvent",
        version = 3,
        target = "horizon_client_lib::hunger::native_living_heal_v3"
    )]
    fn living_heal_v3();
}
