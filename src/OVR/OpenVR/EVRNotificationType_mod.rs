use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRNotificationType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRNotificationType")]
    enum EVRNotificationType: i32 {
        Persistent = 1i32,
        Transient = 0i32,
        Transient_SystemWithUserValue = 2i32,
    }
}
