use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRTrackedCameraFrameType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRTrackedCameraFrameType")]
    enum EVRTrackedCameraFrameType: i32 {
        Distorted = 0i32,
        MAX_CAMERA_FRAME_TYPES = 3i32,
        MaximumUndistorted = 2i32,
        Undistorted = 1i32,
    }
}
