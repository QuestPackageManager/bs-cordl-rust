use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DynamicAtlasPage")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DynamicAtlasPage", feature = "UnityEngine+UIElements+DynamicAtlasPage")]
    class DynamicAtlasPage: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _textureId_k__BackingField: crate::UnityEngine::UIElements::TextureId,
            pub _atlas_k__BackingField: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _format_k__BackingField: crate::UnityEngine::RenderTextureFormat,
            pub _filterMode_k__BackingField: crate::UnityEngine::FilterMode,
            pub _minSize_k__BackingField: crate::UnityEngine::Vector2Int,
            pub _maxSize_k__BackingField: crate::UnityEngine::Vector2Int,
            pub m_1Padding: i32,
            pub m_2Padding: i32,
            pub m_Allocator: __il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D>,
            pub m_Blitter: __il::Gc<crate::UnityEngine::UIElements::UIR::TextureBlitter>,
            pub m_CurrentSize: crate::UnityEngine::Vector2Int,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn Commit();
            inst fn CreateAtlasTexture() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New(format: crate::UnityEngine::RenderTextureFormat, filterMode: crate::UnityEngine::FilterMode, minSize: crate::UnityEngine::Vector2Int, maxSize: crate::UnityEngine::Vector2Int);
            inst fn Remove(alloc: crate::UnityEngine::UIElements::UIR::Allocator2D_Alloc2D);
            inst fn TryAdd(image: __il::Gc<crate::UnityEngine::Texture2D>, alloc: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::Allocator2D_Alloc2D>, rect: __il::ByRefMut<crate::UnityEngine::RectInt>) -> bool;
            inst fn Update(image: __il::Gc<crate::UnityEngine::Texture2D>, rect: crate::UnityEngine::RectInt);
            inst fn UpdateAtlasTexture();
            inst fn _ctor(format: crate::UnityEngine::RenderTextureFormat, filterMode: crate::UnityEngine::FilterMode, minSize: crate::UnityEngine::Vector2Int, maxSize: crate::UnityEngine::Vector2Int) = ".ctor";
            inst fn get_atlas() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn get_disposed() -> bool;
            inst fn get_filterMode() -> crate::UnityEngine::FilterMode;
            inst fn get_format() -> crate::UnityEngine::RenderTextureFormat;
            inst fn get_textureId() -> crate::UnityEngine::UIElements::TextureId;
            inst fn set_atlas(value: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn set_disposed(value: bool);
            inst fn set_textureId(value: crate::UnityEngine::UIElements::TextureId);
        }
    }
}
