use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSwapchainCreateInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSwapchainCreateInfo", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSwapchainCreateInfo")]
    struct XrSwapchainCreateInfo {
        fields {
            pub Type: u32,
            pub Next: __il::Gc<__il::Il2CppObject>,
            pub CreateFlags: u64,
            pub UsageFlags: u64,
            pub Format: i64,
            pub SampleCount: u32,
            pub Width: u32,
            pub Height: u32,
            pub FaceCount: u32,
            pub ArraySize: u32,
            pub MipCount: u32,
        }
    }
}
