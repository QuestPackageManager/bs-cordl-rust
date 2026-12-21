use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ProbeVolumeDebugPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ProbeVolumeDebugPass", feature = "UnityEngine+Rendering+Universal+ProbeVolumeDebugPass")]
    class ProbeVolumeDebugPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_ComputeShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_DepthTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_NormalTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ProbeVolumeDebugPass+WriteApvData")]
            pub WriteApvData = crate::UnityEngine::Rendering::Universal::ProbeVolumeDebugPass_WriteApvData;
        }
        methods {
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, computeShader: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, depthPyramidBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, normalBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn Setup(depthBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, normalBuffer: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, computeShader: __il::Gc<crate::UnityEngine::ComputeShader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ProbeVolumeDebugPass+WriteApvData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ProbeVolumeDebugPass/WriteApvData", feature = "UnityEngine+Rendering+Universal+ProbeVolumeDebugPass+WriteApvData")]
    class ProbeVolumeDebugPass_WriteApvData: __il::Il2CppObject {
        fields {
            pub computeShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub resultBuffer: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub clickCoordinates: crate::UnityEngine::Vector2,
            pub depthBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub normalBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
