use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLevelAnalytics")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelAnalytics", feature = "MultiplayerLevelAnalytics")]
    class MultiplayerLevelAnalytics: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _gameplayEventsDispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>,
            pub _blockLevelGameplayEventsCache: __il::Gc<crate::GlobalNamespace::IBlockLevelGameplayAnalyticsEventsCache>,
        }
        methods {
            inst fn HandleMultiplayerLevelDidFinish(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, multiplayerResultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
