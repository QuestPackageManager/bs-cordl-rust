use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+ListExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections", "ListExtensions", feature = "Unity+Collections+ListExtensions")]
    class ListExtensions: __il::Il2CppObject {
        methods {
            static fn RemoveAtSwapBack<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, index: i32);
            static fn RemoveSwapBack_Predicate_1_1<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, matcher: __il::Gc<crate::System::Predicate_1<T>>) -> bool = "RemoveSwapBack";
            static fn RemoveSwapBack_T0<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, value: T) -> bool = "RemoveSwapBack";
            static fn ToNativeArray<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T>;
            static fn ToNativeList<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeList_1<T>;
        }
    }
}
