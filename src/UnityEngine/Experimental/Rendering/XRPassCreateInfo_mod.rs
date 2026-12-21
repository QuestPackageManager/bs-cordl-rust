use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRPassCreateInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "XRPassCreateInfo", feature = "UnityEngine+Experimental+Rendering+XRPassCreateInfo")]
    struct XRPassCreateInfo {
        fields {
            pub renderTarget: crate::UnityEngine::Rendering::RenderTargetIdentifier,
            pub renderTargetDesc: crate::UnityEngine::RenderTextureDescriptor,
            pub motionVectorRenderTarget: crate::UnityEngine::Rendering::RenderTargetIdentifier,
            pub motionVectorRenderTargetDesc: crate::UnityEngine::RenderTextureDescriptor,
            pub cullingParameters: crate::UnityEngine::Rendering::ScriptableCullingParameters,
            pub occlusionMeshMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub occlusionMeshScale: f32,
            pub renderTargetScaledWidth: i32,
            pub renderTargetScaledHeight: i32,
            pub foveatedRenderingInfo: crate::System::IntPtr,
            pub multipassId: i32,
            pub cullingPassId: i32,
            pub copyDepth: bool,
            pub hasMotionVectorPass: bool,
            pub spaceWarpRightHandedNDC: bool,
            pub isLastCameraPass: bool,
            pub xrSdkRenderPass: crate::UnityEngine::XR::XRDisplaySubsystem_XRRenderPass,
        }
    }
}
