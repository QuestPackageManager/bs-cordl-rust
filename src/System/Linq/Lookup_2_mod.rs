use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Lookup_2")]
cordl_type! {
    #[il2cpp("System.Linq", "Lookup`2", feature = "System+Linq+Lookup_2")]
    class Lookup_2<TKey, TElement>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::IGrouping_2<TKey, TElement>>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>,
            pub groupings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Lookup_2_Grouping<TKey, TElement>>>>,
            pub lastGrouping: __il::Gc<crate::System::Linq::Lookup_2_Grouping<TKey, TElement>>,
            pub count: i32,
        }
        types {
            #[cfg(feature = "System+Linq+Lookup_2+Grouping")]
            pub Grouping = crate::System::Linq::Lookup_2_Grouping<TKey, TElement>;
        }
        methods {
            static fn Create<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>, elementSelector: __il::Gc<crate::System::Func_2<TSource, TElement>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) -> __il::Gc<crate::System::Linq::Lookup_2<TKey, TElement>>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Linq::IGrouping_2<TKey, TElement>>>>;
            inst fn GetGrouping(key: TKey, create: bool) -> __il::Gc<crate::System::Linq::Lookup_2_Grouping<TKey, TElement>>;
            inst fn InternalGetHashCode(key: TKey) -> i32;
            ctor fn New(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            inst fn Resize();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Linq+Lookup_2+Grouping")]
cordl_type! {
    #[il2cpp("System.Linq", "Lookup`2/Grouping", feature = "System+Linq+Lookup_2+Grouping")]
    class Lookup_2_Grouping<TKey, TElement>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<TElement>,
            crate::System::Collections::Generic::IEnumerable_1<TElement>,
            crate::System::Collections::Generic::IList_1<TElement>,
            crate::System::Collections::IEnumerable,
            crate::System::Linq::IGrouping_2<TKey, TElement>,
        }
        fields {
            pub key: TKey,
            pub hashCode: i32,
            pub elements: __il::Gc<__il::Il2CppArray<TElement>>,
            pub count: i32,
            pub hashNext: __il::Gc<crate::System::Linq::Lookup_2_Grouping<TKey, TElement>>,
            pub next: __il::Gc<crate::System::Linq::Lookup_2_Grouping<TKey, TElement>>,
        }
        methods {
            inst fn Add(element: TElement);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TElement>>;
            ctor fn New();
            inst fn System_Collections_Generic_ICollection_TElement__Add(item: TElement) = "System.Collections.Generic.ICollection<TElement>.Add";
            inst fn System_Collections_Generic_ICollection_TElement__Clear() = "System.Collections.Generic.ICollection<TElement>.Clear";
            inst fn System_Collections_Generic_ICollection_TElement__Contains(item: TElement) -> bool = "System.Collections.Generic.ICollection<TElement>.Contains";
            inst fn System_Collections_Generic_ICollection_TElement__CopyTo(array: __il::Gc<__il::Il2CppArray<TElement>>, arrayIndex: i32) = "System.Collections.Generic.ICollection<TElement>.CopyTo";
            inst fn System_Collections_Generic_ICollection_TElement__Remove(item: TElement) -> bool = "System.Collections.Generic.ICollection<TElement>.Remove";
            inst fn System_Collections_Generic_ICollection_TElement__get_Count() -> i32 = "System.Collections.Generic.ICollection<TElement>.get_Count";
            inst fn System_Collections_Generic_ICollection_TElement__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<TElement>.get_IsReadOnly";
            inst fn System_Collections_Generic_IList_TElement__IndexOf(item: TElement) -> i32 = "System.Collections.Generic.IList<TElement>.IndexOf";
            inst fn System_Collections_Generic_IList_TElement__Insert(index: i32, item: TElement) = "System.Collections.Generic.IList<TElement>.Insert";
            inst fn System_Collections_Generic_IList_TElement__RemoveAt(index: i32) = "System.Collections.Generic.IList<TElement>.RemoveAt";
            inst fn System_Collections_Generic_IList_TElement__get_Item(index: i32) -> TElement = "System.Collections.Generic.IList<TElement>.get_Item";
            inst fn System_Collections_Generic_IList_TElement__set_Item(index: i32, value: TElement) = "System.Collections.Generic.IList<TElement>.set_Item";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            inst fn get_Key() -> TKey;
        }
    }
}
