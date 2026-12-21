use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+SettingsSnapshotAnalytics")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "SettingsSnapshotAnalytics", feature = "BeatSaber+Analytics+Settings+SettingsSnapshotAnalytics")]
    class SettingsSnapshotAnalytics: __il::Il2CppObject {
        fields {
            pub _dispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::IPlayerDataModel>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            ctor fn New(dispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>, playerDataModel: __il::Gc<crate::GlobalNamespace::IPlayerDataModel>, settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>);
            static fn TodayInDays() -> i32;
            inst fn TrySendSnapshot();
            inst fn _ctor(dispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>, playerDataModel: __il::Gc<crate::GlobalNamespace::IPlayerDataModel>, settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>) = ".ctor";
        }
    }
}
