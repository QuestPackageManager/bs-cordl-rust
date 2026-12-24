use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionLevelFinishedController")]
cordl_type! {
    #[il2cpp("", "MissionLevelFinishedController", feature = "MissionLevelFinishedController")]
    class MissionLevelFinishedController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _prepareLevelCompletionResults: __il::Gc<crate::GlobalNamespace::PrepareLevelCompletionResults>,
            pub _missionObjectiveCheckersManager: __il::Gc<crate::GlobalNamespace::MissionObjectiveCheckersManager>,
            pub _gameplayManager: __il::Gc<crate::GlobalNamespace::ILevelEndActions>,
            pub _missionLevelSceneSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>,
        }
        methods {
            inst fn HandleLevelFinished();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn StartLevelFinished();
            inst fn _ctor() = ".ctor";
        }
    }
}
