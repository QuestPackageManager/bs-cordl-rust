use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+IDerivedRendergraphContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "IDerivedRendergraphContext", feature = "UnityEngine+Rendering+RenderGraphModule+IDerivedRendergraphContext")]
    interface IDerivedRendergraphContext {
        methods {
            virtual(0) fn FromInternalContext(context: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>);
        }
    }
}
