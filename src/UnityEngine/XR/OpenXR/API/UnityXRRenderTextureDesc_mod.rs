use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+API+UnityXRRenderTextureDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.API", "UnityXRRenderTextureDesc", feature = "UnityEngine+XR+OpenXR+API+UnityXRRenderTextureDesc")]
    struct UnityXRRenderTextureDesc {
        fields {
            pub colorFormat: crate::UnityEngine::XR::OpenXR::API::UnityXRRenderTextureFormat,
            pub color: crate::UnityEngine::XR::OpenXR::API::UnityXRTextureData,
            pub depthFormat: crate::UnityEngine::XR::OpenXR::API::UnityXRDepthTextureFormat,
            pub depth: crate::UnityEngine::XR::OpenXR::API::UnityXRTextureData,
            pub shadingRateFormat: crate::UnityEngine::XR::OpenXR::API::UnityXRShadingRateFormat,
            pub shadingRate: crate::UnityEngine::XR::OpenXR::API::UnityXRTextureData,
            pub width: u32,
            pub height: u32,
            pub textureArrayLength: u32,
            pub flags: u32,
        }
    }
}
