use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+ETrackedDeviceClass")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "ETrackedDeviceClass")]
    enum ETrackedDeviceClass: i32 {
        Controller = 2i32,
        DisplayRedirect = 5i32,
        GenericTracker = 3i32,
        HMD = 1i32,
        Invalid = 0i32,
        Max = 6i32,
        TrackingReference = 4i32,
    }
}
