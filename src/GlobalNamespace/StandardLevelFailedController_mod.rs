use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelFailedController")]
cordl_type! {
    #[il2cpp("", "StandardLevelFailedController", feature = "StandardLevelFailedController")]
    class StandardLevelFailedController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _levelFailedTextEffect: __il::Gc<crate::GlobalNamespace::LevelFailedTextEffect>,
            pub _standardLevelSceneSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>,
            pub _prepareLevelCompletionResults: __il::Gc<crate::GlobalNamespace::PrepareLevelCompletionResults>,
            pub _initData: __il::Gc<crate::GlobalNamespace::StandardLevelFailedController_InitData>,
            pub _gameplayManager: __il::Gc<crate::GlobalNamespace::ILevelEndActions>,
            pub _beatmapObjectSpawnController: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnController>,
            pub _gameSongController: __il::Gc<crate::GlobalNamespace::GameSongController>,
            pub _environmentSpawnRotation: __il::Gc<crate::GlobalNamespace::EnvironmentSpawnRotation>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
        }
        types {
            #[cfg(feature = "StandardLevelFailedController+InitData")]
            pub InitData = crate::GlobalNamespace::StandardLevelFailedController_InitData;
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
#[cfg(feature = "cordl_class_StandardLevelFailedController+InitData")]
cordl_type! {
    #[il2cpp("", "StandardLevelFailedController/InitData", feature = "StandardLevelFailedController+InitData")]
    class StandardLevelFailedController_InitData: __il::Il2CppObject {
        fields {
            pub autoRestart: bool,
        }
        methods {
            ctor fn New(autoRestart: bool);
            inst fn _ctor(autoRestart: bool) = ".ctor";
        }
    }
}
