use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VRTextureUsage")]
cordl_type! {
    #[il2cpp("UnityEngine", "VRTextureUsage")]
    enum VRTextureUsage: i32 {
        DeviceSpecific = 3i32,
        None = 0i32,
        OneEye = 1i32,
        TwoEyes = 2i32,
    }
}
