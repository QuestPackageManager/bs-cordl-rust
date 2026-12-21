use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRControllerAxisType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRControllerAxisType")]
    enum EVRControllerAxisType: i32 {
        k_eControllerAxis_Joystick = 2i32,
        k_eControllerAxis_None = 0i32,
        k_eControllerAxis_TrackPad = 1i32,
        k_eControllerAxis_Trigger = 3i32,
    }
}
