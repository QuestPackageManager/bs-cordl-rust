use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeListExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeListExtensions", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeListExtensions")]
    class UnsafeListExtensions: __il::Il2CppObject {
        methods {
            static fn ArraysEqual<T>(container: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>, other: __il::ByRef<crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>>) -> bool;
            static fn Contains_UnsafeList_1_0<T, U>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>, value: U) -> bool = "Contains";
            static fn Contains_UnsafeList_1_ParallelReader2<T, U>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_ParallelReader<T>, value: U) -> bool = "Contains";
            static fn Contains_UnsafeList_1_ReadOnly1<T, U>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_ReadOnly<T>, value: U) -> bool = "Contains";
            static fn IndexOf_UnsafeList_1_0<T, U>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>, value: U) -> i32 = "IndexOf";
            static fn IndexOf_UnsafeList_1_ParallelReader2<T, U>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_ParallelReader<T>, value: U) -> i32 = "IndexOf";
            static fn IndexOf_UnsafeList_1_ReadOnly1<T, U>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_ReadOnly<T>, value: U) -> i32 = "IndexOf";
        }
    }
}
