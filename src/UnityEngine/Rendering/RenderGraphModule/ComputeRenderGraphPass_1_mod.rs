use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+ComputeRenderGraphPass_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "ComputeRenderGraphPass`1", feature = "UnityEngine+Rendering+RenderGraphModule+ComputeRenderGraphPass_1")]
    class ComputeRenderGraphPass_1<PassData>: crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderGraphPass_2<PassData, __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::ComputeGraphContext>> {
        methods {
            virtual(4) fn Execute(renderGraphContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>);
            ctor fn New();
            virtual(5) fn Release(pool: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool>);
            inst fn _ctor() = ".ctor";
        }
    }
}
