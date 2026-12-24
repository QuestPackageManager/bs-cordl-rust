use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+IComputeRenderGraphBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "IComputeRenderGraphBuilder", feature = "UnityEngine+Rendering+RenderGraphModule+IComputeRenderGraphBuilder")]
    interface IComputeRenderGraphBuilder, contract = IComputeRenderGraphBuilder_Methods {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder,
        }
        methods {
            virtual(0) fn SetRenderFunc<PassData>(renderFunc: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderFunc_2<PassData, __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::ComputeGraphContext>>>);
        }
    }
}
