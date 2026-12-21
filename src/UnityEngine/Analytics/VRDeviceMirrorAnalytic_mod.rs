use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+VRDeviceMirrorAnalytic")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "VRDeviceMirrorAnalytic", feature = "UnityEngine+Analytics+VRDeviceMirrorAnalytic")]
    class VRDeviceMirrorAnalytic: crate::UnityEngine::Analytics::VRDeviceAnalyticBase, fields_at = 0x2c {
        fields {
            pub vr_device_mirror_mode: bool,
        }
        methods {
            static fn CreateVRDeviceMirrorAnalytic() -> __il::Gc<crate::UnityEngine::Analytics::VRDeviceMirrorAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
