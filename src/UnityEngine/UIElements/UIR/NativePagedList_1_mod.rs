use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+NativePagedList_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "NativePagedList`1", feature = "UnityEngine+UIElements+UIR+NativePagedList_1")]
    class NativePagedList_1<T>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub k_PoolCapacity: i32,
            pub m_Pages: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeArray_1<T>>>,
            pub m_LastPage: crate::Unity::Collections::NativeArray_1<T>,
            pub m_CountInLastPage: i32,
            pub m_FirstPageAllocator: crate::UnityEngine::UIElements::UIR::NativePagedList_1_NativeArrayAllocator<T>,
            pub m_OtherPagesAllocator: crate::UnityEngine::UIElements::UIR::NativePagedList_1_NativeArrayAllocator<T>,
            pub m_Enumerator: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<T>>>,
            pub _disposed_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+NativePagedList_1+Enumerator")]
            pub Enumerator = crate::UnityEngine::UIElements::UIR::NativePagedList_1_Enumerator<T>;
            #[cfg(feature = "UnityEngine+UIElements+UIR+NativePagedList_1+NativeArrayAllocator")]
            pub NativeArrayAllocator = crate::UnityEngine::UIElements::UIR::NativePagedList_1_NativeArrayAllocator<T>;
        }
        methods {
            inst fn Add_ByRefMut0(data: __il::ByRefMut<T>) = "Add";
            inst fn Add_T1(data: T) = "Add";
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn GetCount() -> i32;
            inst fn GetPages() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<T>>>;
            ctor fn New(poolCapacity: i32, profilerName: __il::Gc<__il::Il2CppString>, firstPageAllocator: crate::Unity::Collections::Allocator, otherPagesAllocator: crate::Unity::Collections::Allocator);
            inst fn Reset();
            inst fn _ctor(poolCapacity: i32, profilerName: __il::Gc<__il::Il2CppString>, firstPageAllocator: crate::Unity::Collections::Allocator, otherPagesAllocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+NativePagedList_1+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "NativePagedList`1/Enumerator", feature = "UnityEngine+UIElements+UIR+NativePagedList_1+Enumerator")]
    struct NativePagedList_1_Enumerator<T> {
        fields {
            pub m_NativePagedList: __il::Gc<crate::UnityEngine::UIElements::UIR::NativePagedList_1<T>>,
            pub m_CurrentPage: crate::Unity::Collections::NativeArray_1<T>,
            pub m_IndexInCurrentPage: i32,
            pub m_IndexOfCurrentPage: i32,
            pub m_CountInCurrentPage: i32,
        }
        methods {
            inst fn GetNext() -> T;
            inst fn HasNext() -> bool;
            inst fn _ctor(nativePagedList: __il::Gc<crate::UnityEngine::UIElements::UIR::NativePagedList_1<T>>, offset: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+NativePagedList_1+NativeArrayAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "NativePagedList`1/NativeArrayAllocator", feature = "UnityEngine+UIElements+UIR+NativePagedList_1+NativeArrayAllocator")]
    struct NativePagedList_1_NativeArrayAllocator<T> {
        fields {
            pub m_Allocator: crate::Unity::Collections::Allocator,
            pub m_MemoryLabel: crate::Unity::Collections::MemoryLabel,
        }
        methods {
            inst fn CreateArray(length: i32, options: crate::Unity::Collections::NativeArrayOptions) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn _ctor(profilerName: __il::Gc<__il::Il2CppString>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
        }
    }
}
