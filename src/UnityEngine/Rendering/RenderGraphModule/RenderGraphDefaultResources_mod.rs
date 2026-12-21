use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphDefaultResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphDefaultResources", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphDefaultResources")]
    class RenderGraphDefaultResources: __il::Il2CppObject {
        fields {
            pub m_BlackTexture2D: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_WhiteTexture2D: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_ShadowTexture2D: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub _blackTexture_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _whiteTexture_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _clearTextureXR_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _magentaTextureXR_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _blackTextureXR_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _blackTextureArrayXR_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _blackUIntTextureXR_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _blackTexture3DXR_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _whiteTextureXR_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _defaultShadowTexture_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            inst fn Cleanup();
            inst fn InitDefaultResourcesIfNeeded();
            inst fn InitializeForRendering(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_blackTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_blackTexture3DXR() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_blackTextureArrayXR() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_blackTextureXR() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_blackUIntTextureXR() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_clearTextureXR() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_defaultShadowTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_magentaTextureXR() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_whiteTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_whiteTextureXR() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn set_blackTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_blackTexture3DXR(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_blackTextureArrayXR(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_blackTextureXR(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_blackUIntTextureXR(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_clearTextureXR(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_defaultShadowTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_magentaTextureXR(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_whiteTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_whiteTextureXR(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
        }
    }
}
