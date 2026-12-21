use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+BitmapAllocator32")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "BitmapAllocator32", feature = "UnityEngine+UIElements+UIR+BitmapAllocator32")]
    struct BitmapAllocator32 {
        fields {
            pub m_PageHeight: i32,
            pub m_Pages: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::BitmapAllocator32_Page>>,
            pub m_AllocMap: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
            pub m_EntryWidth: i32,
            pub m_EntryHeight: i32,
        }
        consts {
            kPageWidth: i32 = 32i32;
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+BitmapAllocator32+Page")]
            pub Page = crate::UnityEngine::UIElements::UIR::BitmapAllocator32_Page;
        }
        methods {
            inst fn Allocate(storage: __il::Gc<crate::UnityEngine::UIElements::UIR::BaseShaderInfoStorage>) -> crate::UnityEngine::UIElements::UIR::BMPAlloc;
            inst fn Construct(pageHeight: i32, entryWidth: i32, entryHeight: i32);
            static fn CountTrailingZeroes(val: u32) -> u8;
            inst fn ForceFirstAlloc(firstPageX: u16, firstPageY: u16);
            inst fn Free(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc);
            inst fn GetAllocPageAtlasLocation(page: i32, x: __il::ByRefMut<u16>, y: __il::ByRefMut<u16>);
            inst fn get_entryHeight() -> i32;
            inst fn get_entryWidth() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+BitmapAllocator32+Page")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "BitmapAllocator32/Page", feature = "UnityEngine+UIElements+UIR+BitmapAllocator32+Page")]
    struct BitmapAllocator32_Page {
        fields {
            pub x: u16,
            pub y: u16,
            pub freeSlots: i32,
        }
    }
}
