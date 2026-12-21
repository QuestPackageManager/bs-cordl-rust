use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RasterGraphContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RasterGraphContext", feature = "UnityEngine+Rendering+RenderGraphModule+RasterGraphContext")]
    struct RasterGraphContext {
        implements {
            crate::UnityEngine::Rendering::RenderGraphModule::IDerivedRendergraphContext,
        }
        fields {
            pub wrappedContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>,
            pub cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>,
        }
        methods {
            inst fn FromInternalContext(context: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>);
            inst fn GetTextureUVOrigin(textureHandle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureUVOrigin;
            inst fn UnityEngine_Rendering_RenderGraphModule_IDerivedRendergraphContext_GetTextureUVOrigin(textureHandle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureUVOrigin = "UnityEngine.Rendering.RenderGraphModule.IDerivedRendergraphContext.GetTextureUVOrigin";
            inst fn get_defaultResources() -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDefaultResources>;
            inst fn get_renderGraphPool() -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool>;
        }
    }
}
