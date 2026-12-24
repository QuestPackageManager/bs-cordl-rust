use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+IRenderGraphRecorder")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "IRenderGraphRecorder", feature = "UnityEngine+Rendering+RenderGraphModule+IRenderGraphRecorder")]
    interface IRenderGraphRecorder, contract = IRenderGraphRecorder_Methods {
        methods {
            virtual(0) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
        }
    }
}
