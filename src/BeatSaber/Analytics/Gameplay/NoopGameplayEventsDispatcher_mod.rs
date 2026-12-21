use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+NoopGameplayEventsDispatcher")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay", "NoopGameplayEventsDispatcher", feature = "BeatSaber+Analytics+Gameplay+NoopGameplayEventsDispatcher")]
    class NoopGameplayEventsDispatcher: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher,
        }
        fields {
            pub _beatmapAttempt_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender>,
            pub _blockLevel_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender>,
            pub _hmdSession_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender>,
            pub _settingsEvents_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>,
        }
        methods {
            inst fn InitializeAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beatmapAttempt() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender>;
            inst fn get_blockLevel() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender>;
            inst fn get_hmdSession() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender>;
            inst fn get_settingsEvents() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>;
        }
    }
}
