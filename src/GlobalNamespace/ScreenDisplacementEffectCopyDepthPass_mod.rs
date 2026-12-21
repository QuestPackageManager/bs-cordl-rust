use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScreenDisplacementEffectCopyDepthPass")]
cordl_type! {
    #[il2cpp("", "ScreenDisplacementEffectCopyDepthPass", feature = "ScreenDisplacementEffectCopyDepthPass")]
    class ScreenDisplacementEffectCopyDepthPass: crate::UnityEngine::Rendering::Universal::Internal::CopyDepthPass {
        methods {
            ctor fn New(copyDepthShader: __il::Gc<crate::UnityEngine::Shader>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(copyDepthShader: __il::Gc<crate::UnityEngine::Shader>) = ".ctor";
        }
    }
}
