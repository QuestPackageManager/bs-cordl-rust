use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRTrackedCameraFrameLayout")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRTrackedCameraFrameLayout")]
    enum EVRTrackedCameraFrameLayout: i32 {
        HorizontalLayout = 32i32,
        Mono = 1i32,
        Stereo = 2i32,
        VerticalLayout = 16i32,
    }
}
