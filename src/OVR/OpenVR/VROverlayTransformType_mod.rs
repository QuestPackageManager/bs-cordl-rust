use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayTransformType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VROverlayTransformType")]
    enum VROverlayTransformType: i32 {
        VROverlayTransform_Absolute = 0i32,
        VROverlayTransform_SystemOverlay = 2i32,
        VROverlayTransform_TrackedComponent = 3i32,
        VROverlayTransform_TrackedDeviceRelative = 1i32,
    }
}
