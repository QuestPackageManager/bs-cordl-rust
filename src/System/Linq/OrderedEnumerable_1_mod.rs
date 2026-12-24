use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+OrderedEnumerable_1")]
cordl_type! {
    #[il2cpp("System.Linq", "OrderedEnumerable`1", feature = "System+Linq+OrderedEnumerable_1")]
    class OrderedEnumerable_1<TElement>: __il::Il2CppObject, contract = OrderedEnumerable_1_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<TElement>,
            crate::System::Collections::IEnumerable,
            crate::System::Linq::IOrderedEnumerable_1<TElement>,
        }
        fields {
            pub source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TElement>>,
        }
        methods {
            abstract(7) fn GetEnumerableSorter(next: __il::Gc<crate::System::Linq::EnumerableSorter_1<TElement>>) -> __il::Gc<crate::System::Linq::EnumerableSorter_1<TElement>>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TElement>>;
            ctor fn New();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Linq_IOrderedEnumerable_TElement__CreateOrderedEnumerable<TKey>(keySelector: __il::Gc<crate::System::Func_2<TElement, TKey>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>, descending: bool) -> __il::Gc<crate::System::Linq::IOrderedEnumerable_1<TElement>> = "System.Linq.IOrderedEnumerable<TElement>.CreateOrderedEnumerable";
            inst fn _ctor() = ".ctor";
        }
    }
}
