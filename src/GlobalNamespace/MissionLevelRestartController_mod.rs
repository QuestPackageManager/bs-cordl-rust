use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionLevelRestartController")]
cordl_type! {
    #[il2cpp("", "MissionLevelRestartController", feature = "MissionLevelRestartController")]
    class MissionLevelRestartController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILevelRestartController,
        }
        fields {
            pub _prepareLevelCompletionResults: __il::Gc<crate::GlobalNamespace::PrepareLevelCompletionResults>,
            pub _missionObjectiveCheckersManager: __il::Gc<crate::GlobalNamespace::MissionObjectiveCheckersManager>,
            pub _missionLevelSceneSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>,
        }
        methods {
            ctor fn New();
            inst fn RestartLevel();
            inst fn _ctor() = ".ctor";
        }
    }
}
