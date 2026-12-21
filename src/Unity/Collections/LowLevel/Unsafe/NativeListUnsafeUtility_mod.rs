use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeListUnsafeUtility")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeListUnsafeUtility", feature = "Unity+Collections+LowLevel+Unsafe+NativeListUnsafeUtility")]
    class NativeListUnsafeUtility: __il::Il2CppObject {
        methods {
            static fn GetInternalListDataPtrUnchecked<T>(list: __il::ByRefMut<crate::Unity::Collections::NativeList_1<T>>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetUnsafePtr<T>(list: crate::Unity::Collections::NativeList_1<T>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetUnsafeReadOnlyPtr<T>(list: crate::Unity::Collections::NativeList_1<T>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
