use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Allocator2D")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Allocator2D", feature = "UnityEngine+UIElements+UIR+Allocator2D")]
    class Allocator2D: __il::Il2CppObject {
        fields {
            pub m_MinSize: crate::UnityEngine::Vector2Int,
            pub m_MaxSize: crate::UnityEngine::Vector2Int,
            pub m_MaxAllocSize: crate::UnityEngine::Vector2Int,
            pub m_RowHeightBias: i32,
            pub m_Rows: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Row>>>,
            pub m_Areas: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Area>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+Allocator2D+Alloc2D")]
            pub Alloc2D = crate::UnityEngine::UIElements::UIR::Allocator2D_Alloc2D;
            #[cfg(feature = "UnityEngine+UIElements+UIR+Allocator2D+Area")]
            pub Area = crate::UnityEngine::UIElements::UIR::Allocator2D_Area;
            #[cfg(feature = "UnityEngine+UIElements+UIR+Allocator2D+Row")]
            pub Row = crate::UnityEngine::UIElements::UIR::Allocator2D_Row;
        }
        methods {
            static fn BuildAreas(areas: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Area>>>, minSize: crate::UnityEngine::Vector2Int, maxSize: crate::UnityEngine::Vector2Int);
            static fn BuildRowArray(maxRowHeight: i32, rowHeightBias: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Row>>>;
            static fn ComputeMaxAllocSize(areas: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Area>>>, rowHeightBias: i32) -> crate::UnityEngine::Vector2Int;
            inst fn Free(alloc2D: crate::UnityEngine::UIElements::UIR::Allocator2D_Alloc2D);
            ctor fn New(minSize: crate::UnityEngine::Vector2Int, maxSize: crate::UnityEngine::Vector2Int, rowHeightBias: i32);
            inst fn TryAllocate(width: i32, height: i32, alloc2D: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::Allocator2D_Alloc2D>) -> bool;
            inst fn _ctor(minSize: crate::UnityEngine::Vector2Int, maxSize: crate::UnityEngine::Vector2Int, rowHeightBias: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Allocator2D+Alloc2D")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Allocator2D/Alloc2D", feature = "UnityEngine+UIElements+UIR+Allocator2D+Alloc2D")]
    struct Allocator2D_Alloc2D {
        fields {
            pub rect: crate::UnityEngine::RectInt,
            pub row: __il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Row>,
            pub alloc: crate::UnityEngine::UIElements::UIR::Alloc,
        }
        methods {
            inst fn _ctor(row: __il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Row>, alloc: crate::UnityEngine::UIElements::UIR::Alloc, width: i32, height: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Allocator2D+Area")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Allocator2D/Area", feature = "UnityEngine+UIElements+UIR+Allocator2D+Area")]
    class Allocator2D_Area: __il::Il2CppObject {
        fields {
            pub rect: crate::UnityEngine::RectInt,
            pub allocator: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator>,
        }
        methods {
            ctor fn New(rect: crate::UnityEngine::RectInt);
            inst fn _ctor(rect: crate::UnityEngine::RectInt) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Allocator2D+Row")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Allocator2D/Row", feature = "UnityEngine+UIElements+UIR+Allocator2D+Row")]
    class Allocator2D_Row: crate::UnityEngine::UIElements::UIR::LinkedPoolItem_1<__il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Row>> {
        fields {
            pub rect: crate::UnityEngine::RectInt,
            pub area: __il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Area>,
            pub allocator: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator>,
            pub alloc: crate::UnityEngine::UIElements::UIR::Alloc,
            pub next: __il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Row>,
        }
        methods {
            static fn Create() -> __il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Row>;
            ctor fn New();
            static fn Reset(row: __il::Gc<crate::UnityEngine::UIElements::UIR::Allocator2D_Row>);
            inst fn _ctor() = ".ctor";
        }
    }
}
