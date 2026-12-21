use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeSortExtension", feature = "Unity+Collections+NativeSortExtension")]
    class NativeSortExtension: __il::Il2CppObject {
        consts {
            k_IntrosortSizeThreshold: i32 = 16i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+NativeSortExtension+DefaultComparer_1")]
            pub DefaultComparer_1<T> = crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>;
        }
        methods {
            static fn BinarySearch_Il2CppObject_i32_T0<T>(ptr: __il::Gc<__il::Il2CppObject>, length: i32, value: T) -> i32 = "BinarySearch";
            static fn BinarySearch_Il2CppObject_i32_T_U1<T, U>(ptr: __il::Gc<__il::Il2CppObject>, length: i32, value: T, comp: U) -> i32 = "BinarySearch";
            static fn BinarySearch_NativeArray_1_ReadOnly_T4<T>(array: crate::Unity::Collections::NativeArray_1_ReadOnly<T>, value: T) -> i32 = "BinarySearch";
            static fn BinarySearch_NativeArray_1_ReadOnly_T_U5<T, U>(array: crate::Unity::Collections::NativeArray_1_ReadOnly<T>, value: T, comp: U) -> i32 = "BinarySearch";
            static fn BinarySearch_NativeArray_1_T2<T>(array: crate::Unity::Collections::NativeArray_1<T>, value: T) -> i32 = "BinarySearch";
            static fn BinarySearch_NativeArray_1_T_U3<T, U>(array: crate::Unity::Collections::NativeArray_1<T>, value: T, comp: U) -> i32 = "BinarySearch";
            static fn BinarySearch_NativeList_1_T6<T>(list: crate::Unity::Collections::NativeList_1<T>, value: T) -> i32 = "BinarySearch";
            static fn BinarySearch_NativeList_1_T_U7<T, U>(list: crate::Unity::Collections::NativeList_1<T>, value: T, comp: U) -> i32 = "BinarySearch";
            static fn BinarySearch_NativeSlice_1_T10<T>(slice: crate::Unity::Collections::NativeSlice_1<T>, value: T) -> i32 = "BinarySearch";
            static fn BinarySearch_NativeSlice_1_T_U11<T, U>(slice: crate::Unity::Collections::NativeSlice_1<T>, value: T, comp: U) -> i32 = "BinarySearch";
            static fn BinarySearch_UnsafeList_1_T8<T>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>, value: T) -> i32 = "BinarySearch";
            static fn BinarySearch_UnsafeList_1_T_U9<T, U>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>, value: T, comp: U) -> i32 = "BinarySearch";
            static fn CheckComparer<T, U>(array: __il::Gc<__il::Il2CppObject>, length: i32, comp: U);
            static fn CheckStrideMatchesSize<T>(stride: i32);
            static fn HeapSort<T, U>(array: __il::Gc<__il::Il2CppObject>, lo: i32, hi: i32, comp: U);
            static fn HeapSortStruct<T, U>(array: __il::Gc<__il::Il2CppObject>, lo: __il::ByRef<i32>, hi: __il::ByRef<i32>, comp: U);
            static fn Heapify<T, U>(array: __il::Gc<__il::Il2CppObject>, i: i32, n: i32, lo: i32, comp: U);
            static fn HeapifyStruct<T, U>(array: __il::Gc<__il::Il2CppObject>, i: i32, n: i32, lo: __il::ByRef<i32>, comp: U);
            static fn InsertionSort<T, U>(array: __il::Gc<__il::Il2CppObject>, lo: i32, hi: i32, comp: U);
            static fn InsertionSortStruct<T, U>(array: __il::Gc<__il::Il2CppObject>, lo: __il::ByRef<i32>, hi: __il::ByRef<i32>, comp: U);
            static fn IntroSort<T, U>(array: __il::Gc<__il::Il2CppObject>, length: i32, comp: U);
            static fn IntroSortStruct<T, U>(array: __il::Gc<__il::Il2CppObject>, length: i32, comp: U);
            static fn IntroSortStruct_R<T, U>(array: __il::Gc<__il::Il2CppObject>, lo: __il::ByRef<i32>, _hi: __il::ByRef<i32>, depth: i32, comp: U);
            static fn IntroSort_R<T, U>(array: __il::Gc<__il::Il2CppObject>, lo: i32, hi: i32, depth: i32, comp: U);
            static fn Partition<T, U>(array: __il::Gc<__il::Il2CppObject>, lo: i32, hi: i32, comp: U) -> i32;
            static fn PartitionStruct<T, U>(array: __il::Gc<__il::Il2CppObject>, lo: __il::ByRef<i32>, hi: __il::ByRef<i32>, comp: U) -> i32;
            static fn SortJobDefer_NativeList_1_0<T>(list: crate::Unity::Collections::NativeList_1<T>) -> crate::Unity::Collections::SortJobDefer_2<T, crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>> = "SortJobDefer";
            static fn SortJobDefer_U1<T, U>(list: crate::Unity::Collections::NativeList_1<T>, comp: U) -> crate::Unity::Collections::SortJobDefer_2<T, U> = "SortJobDefer";
            static fn SortJob_Il2CppObject_i32_0<T>(array: __il::Gc<__il::Il2CppObject>, length: i32) -> crate::Unity::Collections::SortJob_2<T, crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>> = "SortJob";
            static fn SortJob_Il2CppObject_i32_U1<T, U>(array: __il::Gc<__il::Il2CppObject>, length: i32, comp: U) -> crate::Unity::Collections::SortJob_2<T, U> = "SortJob";
            static fn SortJob_NativeArray_1_2<T>(array: crate::Unity::Collections::NativeArray_1<T>) -> crate::Unity::Collections::SortJob_2<T, crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>> = "SortJob";
            static fn SortJob_NativeArray_1_U3<T, U>(array: crate::Unity::Collections::NativeArray_1<T>, comp: U) -> crate::Unity::Collections::SortJob_2<T, U> = "SortJob";
            static fn SortJob_NativeList_1_4<T>(list: crate::Unity::Collections::NativeList_1<T>) -> crate::Unity::Collections::SortJob_2<T, crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>> = "SortJob";
            static fn SortJob_NativeList_1_U5<T, U>(list: crate::Unity::Collections::NativeList_1<T>, comp: U) -> crate::Unity::Collections::SortJob_2<T, U> = "SortJob";
            static fn SortJob_NativeSlice_1_8<T>(slice: crate::Unity::Collections::NativeSlice_1<T>) -> crate::Unity::Collections::SortJob_2<T, crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>> = "SortJob";
            static fn SortJob_NativeSlice_1_U9<T, U>(slice: crate::Unity::Collections::NativeSlice_1<T>, comp: U) -> crate::Unity::Collections::SortJob_2<T, U> = "SortJob";
            static fn SortJob_UnsafeList_1_6<T>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>) -> crate::Unity::Collections::SortJob_2<T, crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>> = "SortJob";
            static fn SortJob_UnsafeList_1_U7<T, U>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>, comp: U) -> crate::Unity::Collections::SortJob_2<T, U> = "SortJob";
            static fn Sort_Il2CppObject_i32_0<T>(array: __il::Gc<__il::Il2CppObject>, length: i32) = "Sort";
            static fn Sort_Il2CppObject_i32_U1<T, U>(array: __il::Gc<__il::Il2CppObject>, length: i32, comp: U) = "Sort";
            static fn Sort_NativeArray_1_2<T>(array: crate::Unity::Collections::NativeArray_1<T>) = "Sort";
            static fn Sort_NativeArray_1_U3<T, U>(array: crate::Unity::Collections::NativeArray_1<T>, comp: U) = "Sort";
            static fn Sort_NativeList_1_4<T>(list: crate::Unity::Collections::NativeList_1<T>) = "Sort";
            static fn Sort_NativeList_1_U5<T, U>(list: crate::Unity::Collections::NativeList_1<T>, comp: U) = "Sort";
            static fn Sort_NativeSlice_1_8<T>(slice: crate::Unity::Collections::NativeSlice_1<T>) = "Sort";
            static fn Sort_NativeSlice_1_U9<T, U>(slice: crate::Unity::Collections::NativeSlice_1<T>, comp: U) = "Sort";
            static fn Sort_UnsafeList_1_6<T>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>) = "Sort";
            static fn Sort_UnsafeList_1_U7<T, U>(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>, comp: U) = "Sort";
            static fn Swap<T>(array: __il::Gc<__il::Il2CppObject>, lhs: i32, rhs: i32);
            static fn SwapIfGreaterWithItems<T, U>(array: __il::Gc<__il::Il2CppObject>, lhs: i32, rhs: i32, comp: U);
            static fn SwapIfGreaterWithItemsStruct<T, U>(array: __il::Gc<__il::Il2CppObject>, lhs: i32, rhs: i32, comp: U);
            static fn SwapStruct<T>(array: __il::Gc<__il::Il2CppObject>, lhs: i32, rhs: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension+DefaultComparer_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeSortExtension/DefaultComparer`1", feature = "Unity+Collections+NativeSortExtension+DefaultComparer_1")]
    struct NativeSortExtension_DefaultComparer_1<T>, default = zeroed {
        implements {
            crate::System::Collections::Generic::IComparer_1<T>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Compare(x: T, y: T) -> i32;
        }
    }
}
