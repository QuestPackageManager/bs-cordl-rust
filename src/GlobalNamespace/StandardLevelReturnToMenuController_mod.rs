use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelReturnToMenuController")]
cordl_type! {
    #[il2cpp("", "StandardLevelReturnToMenuController", feature = "StandardLevelReturnToMenuController")]
    class StandardLevelReturnToMenuController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IReturnToMenuController,
        }
        fields {
            pub _standardLevelSceneSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>,
            pub _prepareLevelCompletionResults: __il::Gc<crate::GlobalNamespace::PrepareLevelCompletionResults>,
        }
        methods {
            ctor fn New();
            inst fn ReturnToMenu();
            inst fn _ctor() = ".ctor";
        }
    }
}
