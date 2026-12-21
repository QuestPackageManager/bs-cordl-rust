use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextureRegistry")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextureRegistry", feature = "UnityEngine+UIElements+TextureRegistry")]
    class TextureRegistry: __il::Il2CppObject {
        fields {
            pub m_Textures: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TextureRegistry_TextureInfo>>,
            pub m_TextureToId: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Texture>, crate::UnityEngine::UIElements::TextureId>>,
            pub m_FreeIds: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::UIElements::TextureId>>,
        }
        consts {
            maxTextures: i32 = 2048i32;
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TextureRegistry+TextureInfo")]
            pub TextureInfo = crate::UnityEngine::UIElements::TextureRegistry_TextureInfo;
        }
        methods {
            inst fn Acquire(tex: __il::Gc<crate::UnityEngine::Texture>) -> crate::UnityEngine::UIElements::TextureId;
            inst fn AllocAndAcquire(texture: __il::Gc<crate::UnityEngine::Texture>, dynamic: bool) -> crate::UnityEngine::UIElements::TextureId;
            inst fn AllocAndAcquireDynamic() -> crate::UnityEngine::UIElements::TextureId;
            inst fn GetTexture(id: crate::UnityEngine::UIElements::TextureId) -> __il::Gc<crate::UnityEngine::Texture>;
            ctor fn New();
            inst fn Release(id: crate::UnityEngine::UIElements::TextureId);
            inst fn UpdateDynamic(id: crate::UnityEngine::UIElements::TextureId, texture: __il::Gc<crate::UnityEngine::Texture>);
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::UIElements::TextureRegistry>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextureRegistry+TextureInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextureRegistry/TextureInfo", feature = "UnityEngine+UIElements+TextureRegistry+TextureInfo")]
    struct TextureRegistry_TextureInfo {
        fields {
            pub texture: __il::Gc<crate::UnityEngine::Texture>,
            pub dynamic: bool,
            pub refCount: i32,
        }
    }
}
