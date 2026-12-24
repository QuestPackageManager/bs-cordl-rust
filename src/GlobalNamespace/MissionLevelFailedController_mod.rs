use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionLevelFailedController")]
cordl_type! {
    #[il2cpp("", "MissionLevelFailedController", feature = "MissionLevelFailedController")]
    class MissionLevelFailedController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _levelFailedTextEffect: __il::Gc<crate::GlobalNamespace::LevelFailedTextEffect>,
            pub _prepareLevelCompletionResults: __il::Gc<crate::GlobalNamespace::PrepareLevelCompletionResults>,
            pub _missionObjectiveCheckersManager: __il::Gc<crate::GlobalNamespace::MissionObjectiveCheckersManager>,
            pub _initData: __il::Gc<crate::GlobalNamespace::MissionLevelFailedController_InitData>,
            pub _beatmapObjectSpawnController: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnController>,
            pub _gameSongController: __il::Gc<crate::GlobalNamespace::GameSongController>,
            pub _gameplayManager: __il::Gc<crate::GlobalNamespace::ILevelEndActions>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _missionLevelSceneSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>,
        }
        types {
            #[cfg(feature = "MissionLevelFailedController+InitData")]
            pub InitData = crate::GlobalNamespace::MissionLevelFailedController_InitData;
        }
        methods {
            inst fn HandleLevelFailed();
            inst fn LevelFailedCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MissionLevelFailedController+InitData")]
cordl_type! {
    #[il2cpp("", "MissionLevelFailedController/InitData", feature = "MissionLevelFailedController+InitData")]
    class MissionLevelFailedController_InitData: __il::Il2CppObject {
        fields {
            pub autoRestart: bool,
        }
        methods {
            ctor fn New(autoRestart: bool);
            inst fn _ctor(autoRestart: bool) = ".ctor";
        }
    }
}
