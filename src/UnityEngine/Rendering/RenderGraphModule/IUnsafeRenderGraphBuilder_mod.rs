use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+IUnsafeRenderGraphBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "IUnsafeRenderGraphBuilder", feature = "UnityEngine+Rendering+RenderGraphModule+IUnsafeRenderGraphBuilder")]
    interface IUnsafeRenderGraphBuilder, contract = IUnsafeRenderGraphBuilder_Methods {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder,
            crate::UnityEngine::Rendering::RenderGraphModule::IRenderAttachmentRenderGraphBuilder,
        }
        methods {
            virtual(0) fn SetRenderFunc<PassData>(renderFunc: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderFunc_2<PassData, __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::UnsafeGraphContext>>>);
        }
    }
}
