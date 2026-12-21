use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay", "GameplayEventsDispatcher", feature = "BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
    class GameplayEventsDispatcher: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _beatmapAttempt_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender>,
            pub _blockLevel_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender>,
            pub _hmdSession_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender>,
            pub _settingsEvents_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>,
            pub _featureFlags: __il::Gc<crate::BeatSaber::FeatureFlags::IFeatureFlagService>,
            pub _analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>,
            pub _initializationTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        methods {
            inst fn Initialize();
            inst fn InitializeAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InitializeInternalAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New(featureFlags: __il::Gc<crate::BeatSaber::FeatureFlags::IFeatureFlagService>, analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, appId: u64);
            inst fn _ctor(featureFlags: __il::Gc<crate::BeatSaber::FeatureFlags::IFeatureFlagService>, analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, appId: u64) = ".ctor";
            inst fn get_beatmapAttempt() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender>;
            inst fn get_blockLevel() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender>;
            inst fn get_hmdSession() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender>;
            inst fn get_settingsEvents() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>;
            inst fn set_beatmapAttempt(value: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender>);
            inst fn set_blockLevel(value: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender>);
            inst fn set_hmdSession(value: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender>);
            inst fn set_settingsEvents(value: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>);
        }
    }
}
