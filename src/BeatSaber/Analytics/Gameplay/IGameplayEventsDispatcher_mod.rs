use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+IGameplayEventsDispatcher")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay", "IGameplayEventsDispatcher", feature = "BeatSaber+Analytics+Gameplay+IGameplayEventsDispatcher")]
    interface IGameplayEventsDispatcher, contract = IGameplayEventsDispatcher_Methods {
        methods {
            virtual(4) fn InitializeAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(0) fn get_beatmapAttempt() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender>;
            virtual(1) fn get_blockLevel() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender>;
            virtual(2) fn get_hmdSession() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender>;
            virtual(3) fn get_settingsEvents() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>;
        }
    }
}
