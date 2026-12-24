use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelRestartController")]
cordl_type! {
    #[il2cpp("", "StandardLevelRestartController", feature = "StandardLevelRestartController")]
    class StandardLevelRestartController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILevelRestartController,
        }
        fields {
            pub _standardLevelSceneSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>,
            pub _prepareLevelCompletionResults: __il::Gc<crate::GlobalNamespace::PrepareLevelCompletionResults>,
        }
        methods {
            ctor fn New();
            inst fn RestartLevel();
            inst fn _ctor() = ".ctor";
        }
    }
}
