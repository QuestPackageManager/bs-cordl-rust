use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRPlatformSDK")]
cordl_type! {
    #[il2cpp("", "VRPlatformSDK")]
    enum VRPlatformSDK: i32 {
        Oculus = 1i32,
        OpenXR = 0i32,
        Unknown = 2i32,
    }
}
