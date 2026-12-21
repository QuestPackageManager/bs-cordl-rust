use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DeferredPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DeferredPass", feature = "UnityEngine+Rendering+Universal+Internal+DeferredPass")]
    class DeferredPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_DeferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+DeferredPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::Internal::DeferredPass_PassData;
        }
        methods {
            virtual(7) fn Configure(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraTextureDescripor: crate::UnityEngine::RenderTextureDescriptor);
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, deferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>);
            virtual(8) fn OnCameraCleanup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, color: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, depth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, gbuffer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, deferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DeferredPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DeferredPass/PassData", feature = "UnityEngine+Rendering+Universal+Internal+DeferredPass+PassData")]
    class DeferredPass_PassData: __il::Il2CppObject {
        fields {
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>,
            pub shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>,
            pub color: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub gbuffer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub deferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
