use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelAnalytics")]
cordl_type! {
    #[il2cpp("", "StandardLevelAnalytics", feature = "StandardLevelAnalytics")]
    class StandardLevelAnalytics: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _gameplayEventsDispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>,
            pub _blockLevelGameplayAnalyticsEventsCache: __il::Gc<crate::GlobalNamespace::IBlockLevelGameplayAnalyticsEventsCache>,
        }
        methods {
            inst fn HandleStandardLevelDidFinishEvent(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
