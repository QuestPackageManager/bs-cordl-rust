use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Notification_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Notification_t", feature = "OVR+OpenVR+VREvent_Notification_t")]
    struct VREvent_Notification_t {
        fields {
            pub ulUserValue: u64,
            pub notificationId: u32,
        }
    }
}
