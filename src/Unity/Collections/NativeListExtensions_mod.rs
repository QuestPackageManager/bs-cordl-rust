use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeListExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeListExtensions", feature = "Unity+Collections+NativeListExtensions")]
    class NativeListExtensions: __il::Il2CppObject {
        methods {
            static fn ArraysEqual_NativeArray_1_0<T>(container: crate::Unity::Collections::NativeArray_1<T>, other: __il::ByRef<crate::Unity::Collections::NativeList_1<T>>) -> bool = "ArraysEqual";
            static fn ArraysEqual_NativeList_1_1<T>(container: crate::Unity::Collections::NativeList_1<T>, other: __il::ByRef<crate::Unity::Collections::NativeArray_1<T>>) -> bool = "ArraysEqual";
            static fn ArraysEqual_NativeList_1_2<T>(container: crate::Unity::Collections::NativeList_1<T>, other: __il::ByRef<crate::Unity::Collections::NativeList_1<T>>) -> bool = "ArraysEqual";
            static fn ArraysEqual_NativeList_1_3<T>(container: crate::Unity::Collections::NativeList_1<T>, other: __il::ByRef<crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>>) -> bool = "ArraysEqual";
            static fn Contains<T, U>(list: crate::Unity::Collections::NativeList_1<T>, value: U) -> bool;
            static fn IndexOf<T, U>(list: crate::Unity::Collections::NativeList_1<T>, value: U) -> i32;
        }
    }
}
