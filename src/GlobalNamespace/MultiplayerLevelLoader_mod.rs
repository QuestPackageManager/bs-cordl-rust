use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLevelLoader")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelLoader", feature = "MultiplayerLevelLoader")]
    class MultiplayerLevelLoader: __il::Il2CppObject {
        implements {
            crate::Zenject::ITickable,
        }
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _beatmapLevelsEntitlementModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>,
            pub stillDownloadingSongEvent: __il::Gc<crate::System::Action>,
            pub countdownFinishedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>, __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>>>,
            pub _loaderState: crate::GlobalNamespace::MultiplayerLevelLoader_MultiplayerBeatmapLoaderState,
            pub _getBeatmapCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _getBeatmapLevelResultTask: __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::LoadBeatmapLevelDataResult>>,
            pub _gameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>,
            pub _beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>,
            pub _startTime: i64,
            pub _stillDownloadingCalled: bool,
        }
        types {
            #[cfg(feature = "MultiplayerLevelLoader+MultiplayerBeatmapLoaderState")]
            pub MultiplayerBeatmapLoaderState = crate::GlobalNamespace::MultiplayerLevelLoader_MultiplayerBeatmapLoaderState;
        }
        methods {
            inst fn ClearLoading();
            inst fn LoadBeatmapLevelDataAsync(gameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::LoadBeatmapLevelDataResult>>;
            inst fn LoadLevel(gameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>, initialStartTime: i64);
            ctor fn New();
            inst fn SetNewStartTime(newStartTime: i64);
            inst fn Tick();
            inst fn _ctor() = ".ctor";
            inst fn add_countdownFinishedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>, __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>>>);
            inst fn add_stillDownloadingSongEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_countdownFinishedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>, __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>>>);
            inst fn remove_stillDownloadingSongEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerLevelLoader+MultiplayerBeatmapLoaderState")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelLoader/MultiplayerBeatmapLoaderState")]
    enum MultiplayerLevelLoader_MultiplayerBeatmapLoaderState: i32 {
        LoadingBeatmap = 1i32,
        NotLoading = 0i32,
        WaitingForCountdown = 2i32,
    }
}
