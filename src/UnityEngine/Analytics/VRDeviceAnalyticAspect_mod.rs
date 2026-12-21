use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+VRDeviceAnalyticAspect")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "VRDeviceAnalyticAspect", feature = "UnityEngine+Analytics+VRDeviceAnalyticAspect")]
    class VRDeviceAnalyticAspect: crate::UnityEngine::Analytics::VRDeviceAnalyticBase, fields_at = 0x2c {
        fields {
            pub vr_aspect_ratio: f32,
        }
        methods {
            static fn CreateVRDeviceAnalyticAspect() -> __il::Gc<crate::UnityEngine::Analytics::VRDeviceAnalyticAspect>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
