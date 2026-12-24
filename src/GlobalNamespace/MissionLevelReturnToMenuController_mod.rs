use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionLevelReturnToMenuController")]
cordl_type! {
    #[il2cpp("", "MissionLevelReturnToMenuController", feature = "MissionLevelReturnToMenuController")]
    class MissionLevelReturnToMenuController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IReturnToMenuController,
        }
        fields {
            pub _prepareLevelCompletionResults: __il::Gc<crate::GlobalNamespace::PrepareLevelCompletionResults>,
            pub _missionObjectiveCheckersManager: __il::Gc<crate::GlobalNamespace::MissionObjectiveCheckersManager>,
            pub _missionLevelSceneSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>,
        }
        methods {
            ctor fn New();
            inst fn ReturnToMenu();
            inst fn _ctor() = ".ctor";
        }
    }
}
