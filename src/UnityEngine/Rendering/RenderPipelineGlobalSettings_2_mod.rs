use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineGlobalSettings_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderPipelineGlobalSettings`2", feature = "UnityEngine+Rendering+RenderPipelineGlobalSettings_2")]
    class RenderPipelineGlobalSettings_2<TGlobalRenderPipelineSettings, TRenderPipeline>: crate::UnityEngine::Rendering::RenderPipelineGlobalSettings, contract = RenderPipelineGlobalSettings_2_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            virtual(9) fn Reset();
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> TGlobalRenderPipelineSettings;
        }
    }
}
