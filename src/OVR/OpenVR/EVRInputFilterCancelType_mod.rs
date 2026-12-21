use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRInputFilterCancelType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRInputFilterCancelType")]
    enum EVRInputFilterCancelType: i32 {
        VRInputFilterCancel_Momentum = 1i32,
        VRInputFilterCancel_Timers = 0i32,
    }
}
