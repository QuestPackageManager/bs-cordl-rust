use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EDeviceActivityLevel")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EDeviceActivityLevel")]
    enum EDeviceActivityLevel: i32 {
        k_EDeviceActivityLevel_Idle = 0i32,
        k_EDeviceActivityLevel_Standby = 3i32,
        k_EDeviceActivityLevel_Unknown = -1i32,
        k_EDeviceActivityLevel_UserInteraction = 1i32,
        k_EDeviceActivityLevel_UserInteraction_Timeout = 2i32,
    }
}
