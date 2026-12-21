use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+VRDeviceAnalyticBase")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "VRDeviceAnalyticBase", feature = "UnityEngine+Analytics+VRDeviceAnalyticBase")]
    class VRDeviceAnalyticBase: crate::UnityEngine::Analytics::AnalyticsEventBase {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
