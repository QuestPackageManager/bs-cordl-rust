use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+GroupedEnumerable_3")]
cordl_type! {
    #[il2cpp("System.Linq", "GroupedEnumerable`3", feature = "System+Linq+GroupedEnumerable_3")]
    class GroupedEnumerable_3<TSource, TKey, TElement>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::IGrouping_2<TKey, TElement>>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>,
            pub keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>,
            pub elementSelector: __il::Gc<crate::System::Func_2<TSource, TElement>>,
            pub comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>,
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Linq::IGrouping_2<TKey, TElement>>>>;
            ctor fn New(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>, elementSelector: __il::Gc<crate::System::Func_2<TSource, TElement>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>, elementSelector: __il::Gc<crate::System::Func_2<TSource, TElement>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
        }
    }
}
