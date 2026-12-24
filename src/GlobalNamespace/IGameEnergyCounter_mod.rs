use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IGameEnergyCounter")]
cordl_type! {
    #[il2cpp("", "IGameEnergyCounter", feature = "IGameEnergyCounter")]
    interface IGameEnergyCounter, contract = IGameEnergyCounter_Methods {
        methods {
            virtual(0) fn add_didInitEvent(value: __il::Gc<crate::System::Action>);
            virtual(4) fn add_gameEnergyDidChangeEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            virtual(2) fn add_gameEnergyDidReach0Event(value: __il::Gc<crate::System::Action>);
            virtual(8) fn get_batteryEnergy() -> i32;
            virtual(9) fn get_batteryLives() -> i32;
            virtual(7) fn get_energy() -> f32;
            virtual(10) fn get_energyType() -> crate::GlobalNamespace::GameplayModifiers_EnergyType;
            virtual(13) fn get_failOnSaberClash() -> bool;
            virtual(11) fn get_instaFail() -> bool;
            virtual(6) fn get_isInitialized() -> bool;
            virtual(12) fn get_noFail() -> bool;
            virtual(1) fn remove_didInitEvent(value: __il::Gc<crate::System::Action>);
            virtual(5) fn remove_gameEnergyDidChangeEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            virtual(3) fn remove_gameEnergyDidReach0Event(value: __il::Gc<crate::System::Action>);
        }
    }
}
