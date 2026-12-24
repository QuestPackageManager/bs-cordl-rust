use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineAsset_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderPipelineAsset`1", feature = "UnityEngine+Rendering+RenderPipelineAsset_1")]
    class RenderPipelineAsset_1<TRenderPipeline>: crate::UnityEngine::Rendering::RenderPipelineAsset, contract = RenderPipelineAsset_1_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_pipelineType() -> __il::Gc<crate::System::Type>;
            virtual(23) fn get_renderPipelineShaderTag() -> __il::Gc<__il::Il2CppString>;
            inst fn get_renderPipelineType() -> __il::Gc<crate::System::Type>;
        }
    }
}
