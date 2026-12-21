use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRHandSkeletonVersion")]
cordl_type! {
    #[il2cpp("", "OVRHandSkeletonVersion")]
    enum OVRHandSkeletonVersion: i32 {
        OVR = 0i32,
        OpenXR = 1i32,
        Uninitialized = -1i32,
    }
}
