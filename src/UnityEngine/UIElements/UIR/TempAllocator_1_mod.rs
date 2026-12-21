use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+TempAllocator_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "TempAllocator`1", feature = "UnityEngine+UIElements+UIR+TempAllocator_1")]
    class TempAllocator_1<T>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_ExcessMinCapacity: i32,
            pub m_ExcessMaxCapacity: i32,
            pub m_Pool: crate::UnityEngine::UIElements::UIR::TempAllocator_1_Page<T>,
            pub m_Excess: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::TempAllocator_1_Page<T>>>,
            pub m_NextExcessSize: i32,
            pub _disposed_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+TempAllocator_1+Page")]
            pub Page = crate::UnityEngine::UIElements::UIR::TempAllocator_1_Page<T>;
        }
        methods {
            inst fn Alloc(count: i32) -> crate::Unity::Collections::NativeSlice_1<T>;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn DoAlloc(count: i32) -> crate::Unity::Collections::NativeSlice_1<T>;
            ctor fn New(poolCapacity: i32, excessMinCapacity: i32, excessMaxCapacity: i32);
            inst fn ReleaseExcess();
            inst fn Reset();
            inst fn _ctor(poolCapacity: i32, excessMinCapacity: i32, excessMaxCapacity: i32) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+TempAllocator_1+Page")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "TempAllocator`1/Page", feature = "UnityEngine+UIElements+UIR+TempAllocator_1+Page")]
    struct TempAllocator_1_Page<T> {
        fields {
            pub array: crate::Unity::Collections::NativeArray_1<T>,
            pub used: i32,
        }
    }
}
