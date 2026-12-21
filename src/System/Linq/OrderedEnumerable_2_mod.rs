use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+OrderedEnumerable_2")]
cordl_type! {
    #[il2cpp("System.Linq", "OrderedEnumerable`2", feature = "System+Linq+OrderedEnumerable_2")]
    class OrderedEnumerable_2<TElement, TKey>: crate::System::Linq::OrderedEnumerable_1<TElement> {
        fields {
            pub parent: __il::Gc<crate::System::Linq::OrderedEnumerable_1<TElement>>,
            pub keySelector: __il::Gc<crate::System::Func_2<TElement, TKey>>,
            pub comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>,
            pub descending: bool,
        }
        methods {
            virtual(7) fn GetEnumerableSorter(next: __il::Gc<crate::System::Linq::EnumerableSorter_1<TElement>>) -> __il::Gc<crate::System::Linq::EnumerableSorter_1<TElement>>;
            ctor fn New(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TElement>>, keySelector: __il::Gc<crate::System::Func_2<TElement, TKey>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>, descending: bool);
            inst fn _ctor(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TElement>>, keySelector: __il::Gc<crate::System::Func_2<TElement, TKey>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>, descending: bool) = ".ctor";
        }
    }
}
