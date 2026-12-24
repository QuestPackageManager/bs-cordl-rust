use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelGameplayManager")]
cordl_type! {
    #[il2cpp("", "StandardLevelGameplayManager", feature = "StandardLevelGameplayManager")]
    class StandardLevelGameplayManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILevelEndActions,
            crate::GlobalNamespace::ILevelStartController,
        }
        fields {
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _gameSongController: __il::Gc<crate::GlobalNamespace::GameSongController>,
            pub _gameEnergyCounter: __il::Gc<crate::GlobalNamespace::GameEnergyCounter>,
            pub _pauseController: __il::Gc<crate::GlobalNamespace::PauseController>,
            pub _initData: __il::Gc<crate::GlobalNamespace::StandardLevelGameplayManager_InitData>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            pub _returnToMenuController: __il::Gc<crate::GlobalNamespace::IReturnToMenuController>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub levelDidStartEvent: __il::Gc<crate::System::Action>,
            pub levelFinishedEvent: __il::Gc<crate::System::Action>,
            pub levelFailedEvent: __il::Gc<crate::System::Action>,
            pub _gameState: crate::GlobalNamespace::StandardLevelGameplayManager_GameState,
            pub _levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
            pub _prePauseGameState: crate::GlobalNamespace::StandardLevelGameplayManager_GameState,
        }
        types {
            #[cfg(feature = "StandardLevelGameplayManager+GameState")]
            pub GameState = crate::GlobalNamespace::StandardLevelGameplayManager_GameState;
            #[cfg(feature = "StandardLevelGameplayManager+InitData")]
            pub InitData = crate::GlobalNamespace::StandardLevelGameplayManager_InitData;
        }
        methods {
            inst fn Awake();
            inst fn HandleGameEnergyDidReach0();
            inst fn HandlePauseControllerCanPause(canPause: __il::Gc<crate::System::Action_1<bool>>);
            inst fn HandlePauseControllerDidPause();
            inst fn HandlePauseControllerDidResume();
            inst fn HandlePauseControllerDidStartResume();
            inst fn HandleSongDidFinish();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_levelDidStartEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_levelFailedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_levelFinishedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_levelEndStateType() -> crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType;
            inst fn remove_levelDidStartEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_levelFailedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_levelFinishedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_StandardLevelGameplayManager+GameState")]
cordl_type! {
    #[il2cpp("", "StandardLevelGameplayManager/GameState")]
    enum StandardLevelGameplayManager_GameState: i32 {
        Failed = 5i32,
        Finished = 4i32,
        Intro = 0i32,
        Paused = 2i32,
        Playing = 1i32,
        Resuming = 3i32,
    }
}
#[cfg(feature = "cordl_class_StandardLevelGameplayManager+InitData")]
cordl_type! {
    #[il2cpp("", "StandardLevelGameplayManager/InitData", feature = "StandardLevelGameplayManager+InitData")]
    class StandardLevelGameplayManager_InitData: __il::Il2CppObject {
        fields {
            pub continueGameplayWith0Energy: bool,
        }
        methods {
            ctor fn New(continueGameplayWith0Energy: bool);
            inst fn _ctor(continueGameplayWith0Energy: bool) = ".ctor";
        }
    }
}
