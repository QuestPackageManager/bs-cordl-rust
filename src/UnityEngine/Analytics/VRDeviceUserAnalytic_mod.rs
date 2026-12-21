use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+VRDeviceUserAnalytic")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "VRDeviceUserAnalytic", feature = "UnityEngine+Analytics+VRDeviceUserAnalytic")]
    class VRDeviceUserAnalytic: crate::UnityEngine::Analytics::VRDeviceAnalyticBase, fields_at = 0x2c {
        fields {
            pub vr_user_presence: i32,
        }
        methods {
            static fn CreateVRDeviceUserAnalytic() -> __il::Gc<crate::UnityEngine::Analytics::VRDeviceUserAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
