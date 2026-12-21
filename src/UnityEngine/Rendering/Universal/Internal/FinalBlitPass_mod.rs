use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+FinalBlitPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "FinalBlitPass", feature = "UnityEngine+Rendering+Universal+Internal+FinalBlitPass")]
    class FinalBlitPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_Source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass_PassData>,
            pub m_BlitMaterialData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass_BlitMaterialData>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+FinalBlitPass+BlitMaterialData")]
            pub BlitMaterialData = crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass_BlitMaterialData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+FinalBlitPass+BlitPassNames")]
            pub BlitPassNames = crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass_BlitPassNames;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+FinalBlitPass+BlitType")]
            pub BlitType = crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass_BlitType;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+FinalBlitPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass_PassData;
        }
        methods {
            inst fn Dispose();
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, data: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass_PassData>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            inst fn InitPassData(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass_PassData>>, blitType: crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass_BlitType, enableAlphaOutput: bool);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, blitMaterial: __il::Gc<crate::UnityEngine::Material>, blitHDRMaterial: __il::Gc<crate::UnityEngine::Material>);
            virtual(6) fn OnCameraSetup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, src: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, dest: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, overlayUITexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            static fn SetupHDROutput(hdrDisplayColorGamut: crate::UnityEngine::ColorGamut, material: __il::Gc<crate::UnityEngine::Material>, hdrOperation: crate::UnityEngine::Rendering::HDROutputUtils_Operation, hdrOutputParameters: crate::UnityEngine::Vector4, rendersOverlayUI: bool);
            inst fn Setup_RTHandle1(baseDescriptor: crate::UnityEngine::RenderTextureDescriptor, colorHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = "Setup";
            inst fn Setup_RenderTargetHandle0(baseDescriptor: crate::UnityEngine::RenderTextureDescriptor, colorHandle: crate::UnityEngine::Rendering::Universal::RenderTargetHandle) = "Setup";
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, blitMaterial: __il::Gc<crate::UnityEngine::Material>, blitHDRMaterial: __il::Gc<crate::UnityEngine::Material>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+FinalBlitPass+BlitMaterialData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "FinalBlitPass/BlitMaterialData", feature = "UnityEngine+Rendering+Universal+Internal+FinalBlitPass+BlitMaterialData")]
    struct FinalBlitPass_BlitMaterialData {
        fields {
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub nearestSamplerPass: i32,
            pub bilinearSamplerPass: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+FinalBlitPass+BlitPassNames")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "FinalBlitPass/BlitPassNames", feature = "UnityEngine+Rendering+Universal+Internal+FinalBlitPass+BlitPassNames")]
    class FinalBlitPass_BlitPassNames: __il::Il2CppObject {
        consts {
            BilinearSampler: &'static str = "BilinearDebugDraw";
            NearestSampler: &'static str = "NearestDebugDraw";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+FinalBlitPass+BlitType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "FinalBlitPass/BlitType")]
    enum FinalBlitPass_BlitType: i32 {
        Core = 0i32,
        Count = 2i32,
        HDR = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+FinalBlitPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "FinalBlitPass/PassData", feature = "UnityEngine+Rendering+Universal+Internal+FinalBlitPass+PassData")]
    class FinalBlitPass_PassData: __il::Il2CppObject {
        fields {
            pub source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceID: i32,
            pub hdrOutputLuminanceParams: crate::UnityEngine::Vector4,
            pub requireSrgbConversion: bool,
            pub enableAlphaOutput: bool,
            pub blitMaterialData: crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass_BlitMaterialData,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
