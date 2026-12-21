use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMDSessionTracker")]
cordl_type! {
    #[il2cpp("", "HMDSessionTracker", feature = "HMDSessionTracker")]
    class HMDSessionTracker: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _gameplayEventsDispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
            pub _settingsSnapshot: __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsSnapshotAnalytics>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleApplicationQuitting() -> bool;
            inst fn HandleHmdStateChanged(xrSystemEventType: crate::GlobalNamespace::XRSystemEventType);
            inst fn Initialize();
            inst fn InitializeAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New(gameplayEventsDispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>, settingsSnapshot: __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsSnapshotAnalytics>, xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>);
            inst fn StartSession();
            inst fn _ctor(gameplayEventsDispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>, settingsSnapshot: __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsSnapshotAnalytics>, xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>) = ".ctor";
        }
    }
}
