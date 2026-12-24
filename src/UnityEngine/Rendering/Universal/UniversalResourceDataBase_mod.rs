use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalResourceDataBase")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalResourceDataBase", feature = "UnityEngine+Rendering+Universal+UniversalResourceDataBase")]
    class UniversalResourceDataBase: crate::UnityEngine::Rendering::ContextItem, contract = UniversalResourceDataBase_Methods {
        fields {
            pub _isAccessible_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalResourceDataBase+ActiveID")]
            pub ActiveID = crate::UnityEngine::Rendering::Universal::UniversalResourceDataBase_ActiveID;
        }
        methods {
            inst fn CheckAndGetTextureHandle_ByRefMut0(handle: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CheckAndGetTextureHandle";
            inst fn CheckAndGetTextureHandle_ByRefMut1(handle: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>> = "CheckAndGetTextureHandle";
            inst fn CheckAndSetTextureHandle_Il2CppArray1(handle: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>, newHandle: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>) = "CheckAndSetTextureHandle";
            inst fn CheckAndSetTextureHandle_TextureHandle0(handle: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, newHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle) = "CheckAndSetTextureHandle";
            inst fn CheckAndWarnAboutAccessibility() -> bool;
            inst fn EndFrame();
            inst fn InitFrame();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isAccessible() -> bool;
            inst fn set_isAccessible(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalResourceDataBase+ActiveID")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalResourceDataBase/ActiveID")]
    enum UniversalResourceDataBase_ActiveID: i32 {
        BackBuffer = 1i32,
        Camera = 0i32,
    }
}
