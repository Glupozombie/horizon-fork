//! The `living_flying_speed_v3` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `living_flying_speed` with a read-only live view of the entity: `living` reads its current health,
    /// absorption, effects and attributes; a mod may change `speed`. It runs after every
    /// `living_flying_speed` listener and starts from their value. Fires on both sides and on the
    /// client's replayed ticks: register the mod on both and keep the listener a pure function of
    /// its inputs. Implement just one of the two methods unless you want both callbacks.
    /// Named injections for `living_flying_speed_v3` request `hook_version = 3`. Beyond NeoForge: there is
    /// no counterpart.
    #[hook(
        side = "both",
        contract = "listen",
        context = "loop",
        cancellable = false,
        version = 3,
        target = "horizon_client_lib::motion::native_living_flying_speed_v3",
        neoforge = "none (vanilla LivingEntity.getFlyingSpeed; NeoForge adds no event or extension for it)"
    )]
    fn living_flying_speed_v3();
}
