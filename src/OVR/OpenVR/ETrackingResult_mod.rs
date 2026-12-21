use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+ETrackingResult")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "ETrackingResult")]
    enum ETrackingResult: i32 {
        Calibrating_InProgress = 100i32,
        Calibrating_OutOfRange = 101i32,
        Running_OK = 200i32,
        Running_OutOfRange = 201i32,
        Uninitialized = 1i32,
    }
}
