use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DBufferCopyDepthPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DBufferCopyDepthPass", feature = "UnityEngine+Rendering+Universal+DBufferCopyDepthPass")]
    class DBufferCopyDepthPass: crate::UnityEngine::Rendering::Universal::Internal::CopyDepthPass {
        methods {
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, copyDepthShader: __il::Gc<crate::UnityEngine::Shader>, shouldClear: bool, copyToDepth: bool, copyResolvedDepth: bool);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, copyDepthShader: __il::Gc<crate::UnityEngine::Shader>, shouldClear: bool, copyToDepth: bool, copyResolvedDepth: bool) = ".ctor";
        }
    }
}
