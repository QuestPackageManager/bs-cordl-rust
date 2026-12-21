use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+API+UnityXRDepthTextureFormat")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.API", "UnityXRDepthTextureFormat")]
    enum UnityXRDepthTextureFormat: i32 {
        kUnityXRDepthTextureFormat16bit = 1i32,
        kUnityXRDepthTextureFormat24bitOrGreater = 0i32,
        kUnityXRDepthTextureFormatNone = 3i32,
        kUnityXRDepthTextureFormatReference = 2i32,
    }
}
