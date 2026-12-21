use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRSkeletalMotionRange")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRSkeletalMotionRange")]
    enum EVRSkeletalMotionRange: i32 {
        WithController = 0i32,
        WithoutController = 1i32,
    }
}
