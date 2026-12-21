use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RasterRenderGraphPass_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RasterRenderGraphPass`1", feature = "UnityEngine+Rendering+RenderGraphModule+RasterRenderGraphPass_1")]
    class RasterRenderGraphPass_1<PassData>: crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderGraphPass_2<PassData, crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext> {
        methods {
            virtual(4) fn Execute(renderGraphContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>);
            ctor fn New();
            virtual(5) fn Release(pool: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool>);
            inst fn _ctor() = ".ctor";
        }
    }
}
