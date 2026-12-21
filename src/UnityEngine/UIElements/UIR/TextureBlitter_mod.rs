use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+TextureBlitter")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "TextureBlitter", feature = "UnityEngine+UIElements+UIR+TextureBlitter")]
    class TextureBlitter: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_SingleBlit: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::UIR::TextureBlitter_BlitInfo>>,
            pub m_BlitMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_Properties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub m_Viewport: crate::UnityEngine::RectInt,
            pub m_PrevRT: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub m_PendingBlits: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::TextureBlitter_BlitInfo>>,
            pub _disposed_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+TextureBlitter+BlitInfo")]
            pub BlitInfo = crate::UnityEngine::UIElements::UIR::TextureBlitter_BlitInfo;
        }
        methods {
            inst fn BeginBlit(dst: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn BlitOneNow(dst: __il::Gc<crate::UnityEngine::RenderTexture>, src: __il::Gc<crate::UnityEngine::Texture>, srcRect: crate::UnityEngine::RectInt, dstPos: crate::UnityEngine::Vector2Int, addBorder: bool, tint: crate::UnityEngine::Color);
            inst fn Commit(dst: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn DoBlit(blitInfos: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::UIElements::UIR::TextureBlitter_BlitInfo>>, startIndex: i32);
            inst fn EndBlit();
            ctor fn New(capacity: i32);
            inst fn QueueBlit(src: __il::Gc<crate::UnityEngine::Texture>, srcRect: crate::UnityEngine::RectInt, dstPos: crate::UnityEngine::Vector2Int, addBorder: bool, tint: crate::UnityEngine::Color);
            inst fn _ctor(capacity: i32) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+TextureBlitter+BlitInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "TextureBlitter/BlitInfo", feature = "UnityEngine+UIElements+UIR+TextureBlitter+BlitInfo")]
    struct TextureBlitter_BlitInfo {
        fields {
            pub src: __il::Gc<crate::UnityEngine::Texture>,
            pub srcRect: crate::UnityEngine::RectInt,
            pub dstPos: crate::UnityEngine::Vector2Int,
            pub border: i32,
            pub tint: crate::UnityEngine::Color,
        }
    }
}
