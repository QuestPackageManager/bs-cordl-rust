use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLevelAnalytics")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelAnalytics", feature = "MultiplayerLevelAnalytics")]
    class MultiplayerLevelAnalytics: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
        }
        methods {
            inst fn HandleMultiplayerLevelDidFinish(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>, multiplayerResultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
