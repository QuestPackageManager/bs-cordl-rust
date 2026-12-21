use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+MotionVectorRenderPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "MotionVectorRenderPass", feature = "UnityEngine+Rendering+Universal+MotionVectorRenderPass")]
    class MotionVectorRenderPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_Color: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_Depth: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_CameraMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::MotionVectorRenderPass_PassData>,
        }
        consts {
            k_MotionVectorDepthTextureName: &'static str = "_MotionVectorDepthTexture";
            k_MotionVectorTextureName: &'static str = "_MotionVectorTexture";
            k_MotionVectorsLightModeTag: &'static str = "MotionVectors";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+MotionVectorRenderPass+MotionMatrixPassData")]
            pub MotionMatrixPassData = crate::UnityEngine::Rendering::Universal::MotionVectorRenderPass_MotionMatrixPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+MotionVectorRenderPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::MotionVectorRenderPass_PassData;
        }
        methods {
            virtual(7) fn Configure(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraTextureDescriptor: crate::UnityEngine::RenderTextureDescriptor);
            static fn DrawCameraMotionVectors(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, cameraMaterial: __il::Gc<crate::UnityEngine::Material>);
            static fn DrawObjectMotionVectors(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, rendererList: __il::ByRefMut<crate::UnityEngine::Rendering::RendererList>);
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::MotionVectorRenderPass_PassData>, rendererList: crate::UnityEngine::Rendering::RendererList);
            static fn GetDrawingSettings(camera: __il::Gc<crate::UnityEngine::Camera>, supportsDynamicBatching: bool) -> crate::UnityEngine::Rendering::DrawingSettings;
            inst fn InitPassData(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::MotionVectorRenderPass_PassData>>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            inst fn InitRendererLists(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::MotionVectorRenderPass_PassData>>, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, supportsDynamicBatching: bool, context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, useRenderGraph: bool);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, cameraMaterial: __il::Gc<crate::UnityEngine::Material>, opaqueLayerMask: crate::UnityEngine::LayerMask);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, cameraDepthTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, motionVectorColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, motionVectorDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            static fn SetMotionVectorGlobalMatrices(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            static fn SetRenderGraphMotionVectorGlobalMatrices(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            inst fn Setup(color: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, depth: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, cameraMaterial: __il::Gc<crate::UnityEngine::Material>, opaqueLayerMask: crate::UnityEngine::LayerMask) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+MotionVectorRenderPass+MotionMatrixPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "MotionVectorRenderPass/MotionMatrixPassData", feature = "UnityEngine+Rendering+Universal+MotionVectorRenderPass+MotionMatrixPassData")]
    class MotionVectorRenderPass_MotionMatrixPassData: __il::Il2CppObject {
        fields {
            pub motionData: __il::Gc<crate::UnityEngine::Rendering::Universal::MotionVectorsPersistentData>,
            pub xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+MotionVectorRenderPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "MotionVectorRenderPass/PassData", feature = "UnityEngine+Rendering+Universal+MotionVectorRenderPass+PassData")]
    class MotionVectorRenderPass_PassData: __il::Il2CppObject {
        fields {
            pub camera: __il::Gc<crate::UnityEngine::Camera>,
            pub xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
            pub motionVectorColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub motionVectorDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub cameraDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub cameraMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub rendererListHdl: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
            pub rendererList: crate::UnityEngine::Rendering::RendererList,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
