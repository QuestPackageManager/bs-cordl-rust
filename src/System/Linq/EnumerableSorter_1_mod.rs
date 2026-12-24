use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+EnumerableSorter_1")]
cordl_type! {
    #[il2cpp("System.Linq", "EnumerableSorter`1", feature = "System+Linq+EnumerableSorter_1")]
    class EnumerableSorter_1<TElement>: __il::Il2CppObject, contract = EnumerableSorter_1_Methods {
        methods {
            abstract(5) fn CompareKeys(index1: i32, index2: i32) -> i32;
            abstract(4) fn ComputeKeys(elements: __il::Gc<__il::Il2CppArray<TElement>>, count: i32);
            ctor fn New();
            inst fn QuickSort(map: __il::Gc<__il::Il2CppArray<i32>>, left: i32, right: i32);
            inst fn Sort(elements: __il::Gc<__il::Il2CppArray<TElement>>, count: i32) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn _ctor() = ".ctor";
        }
    }
}
