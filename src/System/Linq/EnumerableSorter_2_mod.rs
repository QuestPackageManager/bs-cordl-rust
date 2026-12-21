use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+EnumerableSorter_2")]
cordl_type! {
    #[il2cpp("System.Linq", "EnumerableSorter`2", feature = "System+Linq+EnumerableSorter_2")]
    class EnumerableSorter_2<TElement, TKey>: crate::System::Linq::EnumerableSorter_1<TElement> {
        fields {
            pub keySelector: __il::Gc<crate::System::Func_2<TElement, TKey>>,
            pub comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>,
            pub descending: bool,
            pub next: __il::Gc<crate::System::Linq::EnumerableSorter_1<TElement>>,
            pub keys: __il::Gc<__il::Il2CppArray<TKey>>,
        }
        methods {
            virtual(5) fn CompareKeys(index1: i32, index2: i32) -> i32;
            virtual(4) fn ComputeKeys(elements: __il::Gc<__il::Il2CppArray<TElement>>, count: i32);
            ctor fn New(keySelector: __il::Gc<crate::System::Func_2<TElement, TKey>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>, descending: bool, next: __il::Gc<crate::System::Linq::EnumerableSorter_1<TElement>>);
            inst fn _ctor(keySelector: __il::Gc<crate::System::Func_2<TElement, TKey>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>, descending: bool, next: __il::Gc<crate::System::Linq::EnumerableSorter_1<TElement>>) = ".ctor";
        }
    }
}
