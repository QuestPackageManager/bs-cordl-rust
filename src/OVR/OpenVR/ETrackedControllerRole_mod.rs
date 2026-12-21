use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+ETrackedControllerRole")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "ETrackedControllerRole")]
    enum ETrackedControllerRole: i32 {
        Invalid = 0i32,
        LeftHand = 1i32,
        Max = 4i32,
        OptOut = 3i32,
        RightHand = 2i32,
    }
}
