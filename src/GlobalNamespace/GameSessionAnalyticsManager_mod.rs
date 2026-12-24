use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameSessionAnalyticsManager")]
cordl_type! {
    #[il2cpp("", "GameSessionAnalyticsManager", feature = "GameSessionAnalyticsManager")]
    class GameSessionAnalyticsManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub lastSessionStartTime: f32,
        }
        methods {
            inst fn LogSessionEventOnFocus(hasFocus: bool);
            inst fn LogSessionFinish();
            inst fn LogSessionStart();
            ctor fn New();
            inst fn OnApplicationFocus(hasFocus: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
