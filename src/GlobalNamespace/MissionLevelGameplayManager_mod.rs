use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionLevelGameplayManager")]
cordl_type! {
    #[il2cpp("", "MissionLevelGameplayManager", feature = "MissionLevelGameplayManager")]
    class MissionLevelGameplayManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILevelEndActions,
            crate::GlobalNamespace::ILevelStartController,
        }
        fields {
            pub _missionObjectiveCheckersManager: __il::Gc<crate::GlobalNamespace::MissionObjectiveCheckersManager>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _gameSongController: __il::Gc<crate::GlobalNamespace::GameSongController>,
            pub _gameEnergyCounter: __il::Gc<crate::GlobalNamespace::GameEnergyCounter>,
            pub _pauseController: __il::Gc<crate::GlobalNamespace::PauseController>,
            pub _initData: __il::Gc<crate::GlobalNamespace::MissionLevelGameplayManager_InitData>,
            pub levelDidStartEvent: __il::Gc<crate::System::Action>,
            pub levelFinishedEvent: __il::Gc<crate::System::Action>,
            pub levelFailedEvent: __il::Gc<crate::System::Action>,
            pub _gameState: crate::GlobalNamespace::MissionLevelGameplayManager_GameState,
            pub _prePauseGameState: crate::GlobalNamespace::MissionLevelGameplayManager_GameState,
            pub _levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
        }
        types {
            #[cfg(feature = "MissionLevelGameplayManager+GameState")]
            pub GameState = crate::GlobalNamespace::MissionLevelGameplayManager_GameState;
            #[cfg(feature = "MissionLevelGameplayManager+InitData")]
            pub InitData = crate::GlobalNamespace::MissionLevelGameplayManager_InitData;
        }
        methods {
            inst fn Awake();
            inst fn HandleGameEnergyDidReach0();
            inst fn HandleMissionObjectiveCheckersManagerObjectiveDidFail();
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
#[cfg(feature = "cordl_class_MissionLevelGameplayManager+GameState")]
cordl_type! {
    #[il2cpp("", "MissionLevelGameplayManager/GameState")]
    enum MissionLevelGameplayManager_GameState: i32 {
        Failed = 5i32,
        Finished = 4i32,
        Intro = 0i32,
        Paused = 2i32,
        Playing = 1i32,
        Resuming = 3i32,
    }
}
#[cfg(feature = "cordl_class_MissionLevelGameplayManager+InitData")]
cordl_type! {
    #[il2cpp("", "MissionLevelGameplayManager/InitData", feature = "MissionLevelGameplayManager+InitData")]
    class MissionLevelGameplayManager_InitData: __il::Il2CppObject {
        fields {
            pub failOn0Energy: bool,
        }
        methods {
            ctor fn New(failOn0Energy: bool);
            inst fn _ctor(failOn0Energy: bool) = ".ctor";
        }
    }
}
