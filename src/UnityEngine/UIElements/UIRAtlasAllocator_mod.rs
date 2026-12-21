use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIRAtlasAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIRAtlasAllocator", feature = "UnityEngine+UIElements+UIRAtlasAllocator")]
    class UIRAtlasAllocator: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _maxAtlasSize_k__BackingField: i32,
            pub _maxImageWidth_k__BackingField: i32,
            pub _maxImageHeight_k__BackingField: i32,
            pub _virtualWidth_k__BackingField: i32,
            pub _virtualHeight_k__BackingField: i32,
            pub _physicalWidth_k__BackingField: i32,
            pub _physicalHeight_k__BackingField: i32,
            pub m_FirstUnpartitionedArea: __il::Gc<crate::UnityEngine::UIElements::UIRAtlasAllocator_AreaNode>,
            pub m_OpenRows: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::UIRAtlasAllocator_Row>>>,
            pub m_1SidePadding: i32,
            pub m_2SidePadding: i32,
            pub _disposed_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIRAtlasAllocator+AreaNode")]
            pub AreaNode = crate::UnityEngine::UIElements::UIRAtlasAllocator_AreaNode;
            #[cfg(feature = "UnityEngine+UIElements+UIRAtlasAllocator+Row")]
            pub Row = crate::UnityEngine::UIElements::UIRAtlasAllocator_Row;
        }
        methods {
            inst fn BuildAreas();
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            static fn GetLog2OfNextPower(n: i32) -> i32;
            ctor fn New(initialAtlasSize: i32, maxAtlasSize: i32, sidePadding: i32);
            inst fn TryAllocate(width: i32, height: i32, location: __il::ByRefMut<crate::UnityEngine::RectInt>) -> bool;
            inst fn TryPartitionArea(areaNode: __il::Gc<crate::UnityEngine::UIElements::UIRAtlasAllocator_AreaNode>, rowIndex: i32, rowHeight: i32, minWidth: i32) -> bool;
            inst fn _ctor(initialAtlasSize: i32, maxAtlasSize: i32, sidePadding: i32) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn get_maxAtlasSize() -> i32;
            inst fn get_maxImageHeight() -> i32;
            inst fn get_maxImageWidth() -> i32;
            inst fn get_physicalHeight() -> i32;
            inst fn get_physicalWidth() -> i32;
            inst fn get_virtualHeight() -> i32;
            inst fn get_virtualWidth() -> i32;
            inst fn set_disposed(value: bool);
            inst fn set_physicalHeight(value: i32);
            inst fn set_physicalWidth(value: i32);
            inst fn set_virtualHeight(value: i32);
            inst fn set_virtualWidth(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIRAtlasAllocator+AreaNode")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIRAtlasAllocator/AreaNode", feature = "UnityEngine+UIElements+UIRAtlasAllocator+AreaNode")]
    class UIRAtlasAllocator_AreaNode: __il::Il2CppObject {
        fields {
            pub rect: crate::UnityEngine::RectInt,
            pub previous: __il::Gc<crate::UnityEngine::UIElements::UIRAtlasAllocator_AreaNode>,
            pub next: __il::Gc<crate::UnityEngine::UIElements::UIRAtlasAllocator_AreaNode>,
        }
        methods {
            static fn Acquire(rect: crate::UnityEngine::RectInt) -> __il::Gc<crate::UnityEngine::UIElements::UIRAtlasAllocator_AreaNode>;
            inst fn AddAfter(previous: __il::Gc<crate::UnityEngine::UIElements::UIRAtlasAllocator_AreaNode>);
            ctor fn New();
            inst fn Release();
            inst fn RemoveFromChain();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIRAtlasAllocator+Row")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIRAtlasAllocator/Row", feature = "UnityEngine+UIElements+UIRAtlasAllocator+Row")]
    class UIRAtlasAllocator_Row: __il::Il2CppObject {
        fields {
            pub _offsetX_k__BackingField: i32,
            pub _offsetY_k__BackingField: i32,
            pub _width_k__BackingField: i32,
            pub _height_k__BackingField: i32,
            pub Cursor: i32,
        }
        methods {
            static fn Acquire(offsetX: i32, offsetY: i32, width: i32, height: i32) -> __il::Gc<crate::UnityEngine::UIElements::UIRAtlasAllocator_Row>;
            ctor fn New();
            inst fn Release();
            inst fn _ctor() = ".ctor";
            inst fn get_offsetX() -> i32;
            inst fn get_offsetY() -> i32;
            inst fn get_width() -> i32;
            inst fn set_height(value: i32);
            inst fn set_offsetX(value: i32);
            inst fn set_offsetY(value: i32);
            inst fn set_width(value: i32);
        }
    }
}
