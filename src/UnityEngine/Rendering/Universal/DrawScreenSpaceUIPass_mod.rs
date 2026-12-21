use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DrawScreenSpaceUIPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DrawScreenSpaceUIPass", feature = "UnityEngine+Rendering+Universal+DrawScreenSpaceUIPass")]
    class DrawScreenSpaceUIPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::DrawScreenSpaceUIPass_PassData>,
            pub m_ColorTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_DepthTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_RenderOffscreen: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DrawScreenSpaceUIPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::DrawScreenSpaceUIPass_PassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DrawScreenSpaceUIPass+UnsafePassData")]
            pub UnsafePassData = crate::UnityEngine::Rendering::Universal::DrawScreenSpaceUIPass_UnsafePassData;
        }
        methods {
            static fn ConfigureColorDescriptor(descriptor: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, cameraWidth: i32, cameraHeight: i32);
            static fn ConfigureDepthDescriptor(descriptor: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, depthStencilFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, cameraWidth: i32, cameraHeight: i32);
            inst fn Dispose();
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass_RasterCommandBuffer_DrawScreenSpaceUIPass_PassData0(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DrawScreenSpaceUIPass_PassData>, rendererList: crate::UnityEngine::Rendering::RendererList) = "ExecutePass";
            static fn ExecutePass_UnsafeCommandBuffer_DrawScreenSpaceUIPass_UnsafePassData1(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DrawScreenSpaceUIPass_UnsafePassData>, rendererList: crate::UnityEngine::Rendering::RendererList) = "ExecutePass";
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderOffscreen: bool);
            virtual(6) fn OnCameraSetup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn RenderOffscreen(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, depthStencilFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, output: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderOverlay(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, colorBuffer: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, depthBuffer: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn Setup(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, depthStencilFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderOffscreen: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DrawScreenSpaceUIPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DrawScreenSpaceUIPass/PassData", feature = "UnityEngine+Rendering+Universal+DrawScreenSpaceUIPass+PassData")]
    class DrawScreenSpaceUIPass_PassData: __il::Il2CppObject {
        fields {
            pub rendererList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DrawScreenSpaceUIPass+UnsafePassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DrawScreenSpaceUIPass/UnsafePassData", feature = "UnityEngine+Rendering+Universal+DrawScreenSpaceUIPass+UnsafePassData")]
    class DrawScreenSpaceUIPass_UnsafePassData: __il::Il2CppObject {
        fields {
            pub rendererList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
            pub colorTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
