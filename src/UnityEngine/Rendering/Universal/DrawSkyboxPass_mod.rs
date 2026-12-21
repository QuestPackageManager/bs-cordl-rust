use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DrawSkyboxPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DrawSkyboxPass", feature = "UnityEngine+Rendering+Universal+DrawSkyboxPass")]
    class DrawSkyboxPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DrawSkyboxPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::DrawSkyboxPass_PassData;
        }
        methods {
            inst fn CreateSkyBoxRendererList(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle;
            inst fn CreateSkyboxRendererList(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> crate::UnityEngine::Rendering::RendererList;
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, rendererList: crate::UnityEngine::Rendering::RendererList);
            inst fn InitPassData(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::DrawSkyboxPass_PassData>>, xr: __il::ByRef<__il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>>, handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, context: crate::UnityEngine::Rendering::ScriptableRenderContext, colorTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, depthTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, skyboxMaterial: __il::Gc<crate::UnityEngine::Material>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DrawSkyboxPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DrawSkyboxPass/PassData", feature = "UnityEngine+Rendering+Universal+DrawSkyboxPass+PassData")]
    class DrawSkyboxPass_PassData: __il::Il2CppObject {
        fields {
            pub xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
            pub skyRendererListHandle: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
