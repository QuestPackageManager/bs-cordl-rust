use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRNotificationError")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRNotificationError")]
    enum EVRNotificationError: i32 {
        InvalidNotificationId = 100i32,
        InvalidOverlayHandle = 102i32,
        NotificationQueueFull = 101i32,
        OK = 0i32,
        SystemWithUserValueAlreadyExists = 103i32,
    }
}
