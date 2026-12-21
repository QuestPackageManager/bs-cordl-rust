use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+ArraySortHelper_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "ArraySortHelper`1", feature = "System+Collections+Generic+ArraySortHelper_1")]
    class ArraySortHelper_1<T>: __il::Il2CppObject {
        methods {
            inst fn BinarySearch(array: __il::Gc<__il::Il2CppArray<T>>, index: i32, length: i32, value: T, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) -> i32;
            static fn DownHeap(keys: __il::Gc<__il::Il2CppArray<T>>, i: i32, n: i32, lo: i32, comparer: __il::Gc<crate::System::Comparison_1<T>>);
            static fn Heapsort(keys: __il::Gc<__il::Il2CppArray<T>>, lo: i32, hi: i32, comparer: __il::Gc<crate::System::Comparison_1<T>>);
            static fn InsertionSort(keys: __il::Gc<__il::Il2CppArray<T>>, lo: i32, hi: i32, comparer: __il::Gc<crate::System::Comparison_1<T>>);
            static fn InternalBinarySearch(array: __il::Gc<__il::Il2CppArray<T>>, index: i32, length: i32, value: T, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) -> i32;
            static fn IntroSort(keys: __il::Gc<__il::Il2CppArray<T>>, lo: i32, hi: i32, depthLimit: i32, comparer: __il::Gc<crate::System::Comparison_1<T>>);
            static fn IntrospectiveSort(keys: __il::Gc<__il::Il2CppArray<T>>, left: i32, length: i32, comparer: __il::Gc<crate::System::Comparison_1<T>>);
            ctor fn New();
            static fn PickPivotAndPartition(keys: __il::Gc<__il::Il2CppArray<T>>, lo: i32, hi: i32, comparer: __il::Gc<crate::System::Comparison_1<T>>) -> i32;
            static fn Sort_Comparison_1_1(keys: __il::Gc<__il::Il2CppArray<T>>, index: i32, length: i32, comparer: __il::Gc<crate::System::Comparison_1<T>>) = "Sort";
            inst fn Sort_IComparer_1_0(keys: __il::Gc<__il::Il2CppArray<T>>, index: i32, length: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) = "Sort";
            static fn Swap(a: __il::Gc<__il::Il2CppArray<T>>, i: i32, j: i32);
            static fn SwapIfGreater(keys: __il::Gc<__il::Il2CppArray<T>>, comparer: __il::Gc<crate::System::Comparison_1<T>>, a: i32, b: i32);
            inst fn _ctor() = ".ctor";
            static fn get_Default() -> __il::Gc<crate::System::Collections::Generic::ArraySortHelper_1<T>>;
        }
    }
}
