use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialRestartController")]
cordl_type! {
    #[il2cpp("", "TutorialRestartController", feature = "TutorialRestartController")]
    class TutorialRestartController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILevelRestartController,
        }
        fields {
            pub _tutorialSceneSetupData: __il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupData>,
        }
        methods {
            ctor fn New();
            inst fn RestartLevel();
            inst fn _ctor() = ".ctor";
        }
    }
}
