use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+XROcclusionMeshPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "XROcclusionMeshPass", feature = "UnityEngine+Rendering+Universal+XROcclusionMeshPass")]
    class XROcclusionMeshPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::XROcclusionMeshPass_PassData>,
            pub m_IsActiveTargetBackBuffer: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+XROcclusionMeshPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::XROcclusionMeshPass_PassData;
        }
        methods {
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, data: __il::Gc<crate::UnityEngine::Rendering::Universal::XROcclusionMeshPass_PassData>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, cameraColorAttachment: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, cameraDepthAttachment: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+XROcclusionMeshPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "XROcclusionMeshPass/PassData", feature = "UnityEngine+Rendering+Universal+XROcclusionMeshPass+PassData")]
    class XROcclusionMeshPass_PassData: __il::Il2CppObject {
        fields {
            pub xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
            pub cameraColorAttachment: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub cameraDepthAttachment: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub isActiveTargetBackBuffer: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
