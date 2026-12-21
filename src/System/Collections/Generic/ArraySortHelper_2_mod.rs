use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+ArraySortHelper_2")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "ArraySortHelper`2", feature = "System+Collections+Generic+ArraySortHelper_2")]
    class ArraySortHelper_2<TKey, TValue>: __il::Il2CppObject {
        methods {
            static fn DownHeap(keys: __il::Gc<__il::Il2CppArray<TKey>>, values: __il::Gc<__il::Il2CppArray<TValue>>, i: i32, n: i32, lo: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>);
            static fn Heapsort(keys: __il::Gc<__il::Il2CppArray<TKey>>, values: __il::Gc<__il::Il2CppArray<TValue>>, lo: i32, hi: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>);
            static fn InsertionSort(keys: __il::Gc<__il::Il2CppArray<TKey>>, values: __il::Gc<__il::Il2CppArray<TValue>>, lo: i32, hi: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>);
            static fn IntroSort(keys: __il::Gc<__il::Il2CppArray<TKey>>, values: __il::Gc<__il::Il2CppArray<TValue>>, lo: i32, hi: i32, depthLimit: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>);
            static fn IntrospectiveSort(keys: __il::Gc<__il::Il2CppArray<TKey>>, values: __il::Gc<__il::Il2CppArray<TValue>>, left: i32, length: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>);
            ctor fn New();
            static fn PickPivotAndPartition(keys: __il::Gc<__il::Il2CppArray<TKey>>, values: __il::Gc<__il::Il2CppArray<TValue>>, lo: i32, hi: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>) -> i32;
            inst fn Sort(keys: __il::Gc<__il::Il2CppArray<TKey>>, values: __il::Gc<__il::Il2CppArray<TValue>>, index: i32, length: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>);
            static fn Swap(keys: __il::Gc<__il::Il2CppArray<TKey>>, values: __il::Gc<__il::Il2CppArray<TValue>>, i: i32, j: i32);
            static fn SwapIfGreaterWithItems(keys: __il::Gc<__il::Il2CppArray<TKey>>, values: __il::Gc<__il::Il2CppArray<TValue>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>, a: i32, b: i32);
            inst fn _ctor() = ".ctor";
            static fn get_Default() -> __il::Gc<crate::System::Collections::Generic::ArraySortHelper_2<TKey, TValue>>;
        }
    }
}
