use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DynamicAtlas")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DynamicAtlas", feature = "UnityEngine+UIElements+DynamicAtlas")]
    class DynamicAtlas: crate::UnityEngine::UIElements::AtlasBase {
        fields {
            pub m_Database: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Texture>, __il::Gc<crate::UnityEngine::UIElements::DynamicAtlas_TextureInfo>>>,
            pub m_PointPage: __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasPage>,
            pub m_BilinearPage: __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasPage>,
            pub m_ColorSpace: crate::UnityEngine::ColorSpace,
            pub m_Panels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::IPanel>>>,
            pub m_MinAtlasSize: i32,
            pub m_MaxAtlasSize: i32,
            pub m_MaxSubTextureSize: i32,
            pub m_ActiveFilters: crate::UnityEngine::UIElements::DynamicAtlasFilters,
            pub m_CustomFilter: __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasCustomFilter>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+DynamicAtlas+TextureInfo")]
            pub TextureInfo = crate::UnityEngine::UIElements::DynamicAtlas_TextureInfo;
        }
        methods {
            inst fn DestroyPages();
            inst fn InitPages();
            static fn IsTextureFormatSupported(format: crate::UnityEngine::TextureFormat) -> bool;
            virtual(10) fn IsTextureValid(texture: __il::Gc<crate::UnityEngine::Texture2D>, atlasFilterMode: crate::UnityEngine::FilterMode) -> bool;
            ctor fn New();
            virtual(7) fn OnAssignedToPanel(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            virtual(8) fn OnRemovedFromPanel(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            virtual(9) fn OnUpdateDynamicTextures(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            virtual(6) fn Reset();
            virtual(5) fn ReturnAtlas(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, src: __il::Gc<crate::UnityEngine::Texture2D>, atlas: crate::UnityEngine::UIElements::TextureId);
            virtual(4) fn TryGetAtlas(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, src: __il::Gc<crate::UnityEngine::Texture2D>, atlas: __il::ByRefMut<crate::UnityEngine::UIElements::TextureId>, atlasRect: __il::ByRefMut<crate::UnityEngine::RectInt>) -> bool;
            inst fn _ctor() = ".ctor";
            static fn get_defaultFilters() -> crate::UnityEngine::UIElements::DynamicAtlasFilters;
            inst fn get_isInitialized() -> bool;
            inst fn get_maxSubTextureSize() -> i32;
            inst fn set_activeFilters(value: crate::UnityEngine::UIElements::DynamicAtlasFilters);
            inst fn set_customFilter(value: __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasCustomFilter>);
            inst fn set_maxAtlasSize(value: i32);
            inst fn set_maxSubTextureSize(value: i32);
            inst fn set_minAtlasSize(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DynamicAtlas+TextureInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DynamicAtlas/TextureInfo", feature = "UnityEngine+UIElements+DynamicAtlas+TextureInfo")]
    class DynamicAtlas_TextureInfo: crate::UnityEngine::UIElements::UIR::LinkedPoolItem_1<__il::Gc<crate::UnityEngine::UIElements::DynamicAtlas_TextureInfo>> {
        fields {
            pub page: __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasPage>,
            pub counter: i32,
            pub alloc: crate::UnityEngine::UIElements::UIR::Allocator2D_Alloc2D,
            pub rect: crate::UnityEngine::RectInt,
        }
        methods {
            static fn Create() -> __il::Gc<crate::UnityEngine::UIElements::DynamicAtlas_TextureInfo>;
            ctor fn New();
            static fn Reset(info: __il::Gc<crate::UnityEngine::UIElements::DynamicAtlas_TextureInfo>);
            inst fn _ctor() = ".ctor";
        }
    }
}
