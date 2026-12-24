use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialReturnToMenuController")]
cordl_type! {
    #[il2cpp("", "TutorialReturnToMenuController", feature = "TutorialReturnToMenuController")]
    class TutorialReturnToMenuController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IReturnToMenuController,
        }
        fields {
            pub _tutorialSceneSetupData: __il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupData>,
        }
        methods {
            ctor fn New();
            inst fn ReturnToMenu();
            inst fn _ctor() = ".ctor";
        }
    }
}
