use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelAnalytics")]
cordl_type! {
    #[il2cpp("", "StandardLevelAnalytics", feature = "StandardLevelAnalytics")]
    class StandardLevelAnalytics: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
        }
        methods {
            inst fn HandleStandardLevelDidFinishEvent(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
