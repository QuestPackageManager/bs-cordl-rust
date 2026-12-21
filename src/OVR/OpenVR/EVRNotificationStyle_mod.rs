use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRNotificationStyle")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRNotificationStyle")]
    enum EVRNotificationStyle: i32 {
        Application = 100i32,
        Contact_Active = 202i32,
        Contact_Disabled = 200i32,
        Contact_Enabled = 201i32,
        None = 0i32,
    }
}
