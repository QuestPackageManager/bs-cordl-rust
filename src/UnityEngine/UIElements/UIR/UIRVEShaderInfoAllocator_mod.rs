use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+UIRVEShaderInfoAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "UIRVEShaderInfoAllocator", feature = "UnityEngine+UIElements+UIR+UIRVEShaderInfoAllocator")]
    class UIRVEShaderInfoAllocator: __il::Il2CppObject {
        fields {
            pub m_Storage: __il::Gc<crate::UnityEngine::UIElements::UIR::BaseShaderInfoStorage>,
            pub m_TransformAllocator: crate::UnityEngine::UIElements::UIR::BitmapAllocator32,
            pub m_ClipRectAllocator: crate::UnityEngine::UIElements::UIR::BitmapAllocator32,
            pub m_OpacityAllocator: crate::UnityEngine::UIElements::UIR::BitmapAllocator32,
            pub m_ColorAllocator: crate::UnityEngine::UIElements::UIR::BitmapAllocator32,
            pub m_TextSettingsAllocator: crate::UnityEngine::UIElements::UIR::BitmapAllocator32,
            pub m_StorageReallyCreated: bool,
            pub m_ColorSpace: crate::UnityEngine::ColorSpace,
        }
        methods {
            static fn AcquireDefaultShaderInfoTexture();
            inst fn AllocClipRect() -> crate::UnityEngine::UIElements::UIR::BMPAlloc;
            inst fn AllocColor() -> crate::UnityEngine::UIElements::UIR::BMPAlloc;
            inst fn AllocOpacity() -> crate::UnityEngine::UIElements::UIR::BMPAlloc;
            inst fn AllocTextCoreSettings(settings: crate::UnityEngine::UIElements::UIR::TextCoreSettings) -> crate::UnityEngine::UIElements::UIR::BMPAlloc;
            static fn AllocToTexelCoord(allocator: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::BitmapAllocator32>, alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> crate::UnityEngine::Vector2Int;
            inst fn AllocTransform() -> crate::UnityEngine::UIElements::UIR::BMPAlloc;
            static fn AtlasRectMatchesPage(allocator: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::BitmapAllocator32>, defAlloc: crate::UnityEngine::UIElements::UIR::BMPAlloc, atlasRect: crate::UnityEngine::RectInt) -> bool;
            inst fn ClipRectAllocToVertexData(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> crate::UnityEngine::Color32;
            inst fn ColorAllocToVertexData(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> crate::UnityEngine::Color32;
            inst fn Dispose();
            inst fn FreeClipRect(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc);
            inst fn FreeColor(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc);
            inst fn FreeOpacity(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc);
            inst fn FreeTextCoreSettings(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc);
            inst fn FreeTransform(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc);
            inst fn IssuePendingStorageChanges();
            ctor fn New(colorSpace: crate::UnityEngine::ColorSpace);
            inst fn OpacityAllocToVertexData(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> crate::UnityEngine::Color32;
            inst fn ReallyCreateStorage();
            static fn ReleaseDefaultShaderInfoTexture();
            inst fn SetClipRectValue(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc, clipRect: crate::UnityEngine::Vector4);
            inst fn SetColorValue(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc, color: crate::UnityEngine::Color);
            inst fn SetOpacityValue(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc, opacity: f32);
            inst fn SetTextCoreSettingValue(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc, settings: crate::UnityEngine::UIElements::UIR::TextCoreSettings);
            inst fn SetTransformValue(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc, xform: crate::UnityEngine::Matrix4x4);
            inst fn TextCoreSettingsToVertexData(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> crate::UnityEngine::Color32;
            inst fn TransformAllocToVertexData(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> crate::UnityEngine::Color32;
            inst fn _ctor(colorSpace: crate::UnityEngine::ColorSpace) = ".ctor";
            inst fn get_atlas() -> __il::Gc<crate::UnityEngine::Texture>;
            static fn get_pageHeight() -> i32;
            static fn get_pageWidth() -> i32;
        }
    }
}
