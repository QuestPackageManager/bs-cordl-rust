use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Universal2DResourceData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "Universal2DResourceData", feature = "UnityEngine+Rendering+Universal+Universal2DResourceData")]
    class Universal2DResourceData: crate::UnityEngine::Rendering::Universal::UniversalResourceDataBase {
        fields {
            pub _lightTextures: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>>,
            pub _cameraNormalsTexture: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub _normalsDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _shadowTextures: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>>,
            pub _shadowDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _upscaleTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _cameraSortingLayerTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            inst fn CheckAndGetTextureHandle(handle: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>>;
            inst fn CheckAndSetTextureHandle(handle: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>>>, newHandle: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>>);
            ctor fn New();
            virtual(4) fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_cameraSortingLayerTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_lightTextures() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>>;
            inst fn get_normalsDepth() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_normalsTexture() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>;
            inst fn get_shadowDepth() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_shadowTextures() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>>;
            inst fn get_upscaleTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn set_cameraSortingLayerTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_lightTextures(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>>);
            inst fn set_normalsDepth(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_normalsTexture(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>);
            inst fn set_shadowDepth(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_shadowTextures(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>>);
            inst fn set_upscaleTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
        }
    }
}
