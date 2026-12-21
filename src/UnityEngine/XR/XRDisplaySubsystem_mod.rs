use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+XRDisplaySubsystem+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRDisplaySubsystem/BindingsMarshaller", feature = "UnityEngine+XR+XRDisplaySubsystem+BindingsMarshaller")]
    class XRDisplaySubsystem_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(xrDisplaySubsystem: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+XRDisplaySubsystem+LateLatchNode")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRDisplaySubsystem/LateLatchNode")]
    enum XRDisplaySubsystem_LateLatchNode: i32 {
        Head = 0i32,
        LeftHand = 1i32,
        RightHand = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+XRDisplaySubsystem+TextureLayout")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRDisplaySubsystem/TextureLayout")]
    enum XRDisplaySubsystem_TextureLayout: i32 {
        SeparateTexture2Ds = 4i32,
        SingleTexture2D = 2i32,
        Texture2DArray = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+XRDisplaySubsystem+XRBlitParams")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRDisplaySubsystem/XRBlitParams", feature = "UnityEngine+XR+XRDisplaySubsystem+XRBlitParams")]
    struct XRDisplaySubsystem_XRBlitParams {
        fields {
            pub srcTex: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub srcTexArraySlice: i32,
            pub srcRect: crate::UnityEngine::Rect,
            pub destRect: crate::UnityEngine::Rect,
            pub foveatedRenderingInfo: crate::System::IntPtr,
            pub srcHdrEncoded: bool,
            pub srcHdrColorGamut: crate::UnityEngine::ColorGamut,
            pub srcHdrMaxLuminance: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+XRDisplaySubsystem+XRMirrorViewBlitDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRDisplaySubsystem/XRMirrorViewBlitDesc", feature = "UnityEngine+XR+XRDisplaySubsystem+XRMirrorViewBlitDesc")]
    struct XRDisplaySubsystem_XRMirrorViewBlitDesc {
        fields {
            pub displaySubsystemInstance: crate::System::IntPtr,
            pub nativeBlitAvailable: bool,
            pub nativeBlitInvalidStates: bool,
            pub blitParamsCount: i32,
        }
        methods {
            inst fn GetBlitParameter(blitParameterIndex: i32, blitParameter: __il::ByRefMut<crate::UnityEngine::XR::XRDisplaySubsystem_XRBlitParams>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+XRDisplaySubsystem+XRRenderParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRDisplaySubsystem/XRRenderParameter", feature = "UnityEngine+XR+XRDisplaySubsystem+XRRenderParameter")]
    struct XRDisplaySubsystem_XRRenderParameter {
        fields {
            pub view: crate::UnityEngine::Matrix4x4,
            pub projection: crate::UnityEngine::Matrix4x4,
            pub viewport: crate::UnityEngine::Rect,
            pub occlusionMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub visibleMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub textureArraySlice: i32,
            pub previousView: crate::UnityEngine::Matrix4x4,
            pub isPreviousViewValid: bool,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+XRDisplaySubsystem+XRRenderPass")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRDisplaySubsystem/XRRenderPass", feature = "UnityEngine+XR+XRDisplaySubsystem+XRRenderPass")]
    struct XRDisplaySubsystem_XRRenderPass {
        fields {
            pub displaySubsystemInstance: crate::System::IntPtr,
            pub renderPassIndex: i32,
            pub renderTarget: crate::UnityEngine::Rendering::RenderTargetIdentifier,
            pub renderTargetDesc: crate::UnityEngine::RenderTextureDescriptor,
            pub renderTargetScaledWidth: i32,
            pub renderTargetScaledHeight: i32,
            pub hasMotionVectorPass: bool,
            pub motionVectorRenderTarget: crate::UnityEngine::Rendering::RenderTargetIdentifier,
            pub motionVectorRenderTargetDesc: crate::UnityEngine::RenderTextureDescriptor,
            pub shouldFillOutDepth: bool,
            pub spaceWarpRightHandedNDC: bool,
            pub cullingPassIndex: i32,
            pub foveatedRenderingInfo: crate::System::IntPtr,
        }
        methods {
            inst fn GetRenderParameter(camera: __il::Gc<crate::UnityEngine::Camera>, renderParameterIndex: i32, renderParameter: __il::ByRefMut<crate::UnityEngine::XR::XRDisplaySubsystem_XRRenderParameter>);
            inst fn GetRenderParameterCount() -> i32;
            static fn GetRenderParameter_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::XR::XRDisplaySubsystem_XRRenderPass>, camera: crate::System::IntPtr, renderParameterIndex: i32, renderParameter: __il::ByRefMut<crate::UnityEngine::XR::XRDisplaySubsystem_XRRenderParameter>);
        }
    }
}
