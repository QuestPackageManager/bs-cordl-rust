use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphContext", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphContext")]
    struct RenderGraphContext {
        implements {
            crate::UnityEngine::Rendering::RenderGraphModule::IDerivedRendergraphContext,
        }
        fields {
            pub wrappedContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>,
        }
        methods {
            inst fn FromInternalContext(context: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>);
            inst fn get_cmd() -> __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>;
            inst fn get_defaultResources() -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDefaultResources>;
            inst fn get_renderContext() -> crate::UnityEngine::Rendering::ScriptableRenderContext;
            inst fn get_renderGraphPool() -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool>;
        }
    }
}
