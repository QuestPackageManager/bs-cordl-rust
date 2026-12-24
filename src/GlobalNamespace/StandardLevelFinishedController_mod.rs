use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelFinishedController")]
cordl_type! {
    #[il2cpp("", "StandardLevelFinishedController", feature = "StandardLevelFinishedController")]
    class StandardLevelFinishedController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _standardLevelSceneSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>,
            pub _prepareLevelCompletionResults: __il::Gc<crate::GlobalNamespace::PrepareLevelCompletionResults>,
            pub _gameplayManager: __il::Gc<crate::GlobalNamespace::ILevelEndActions>,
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
