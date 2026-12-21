use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IntervalTree+IntervalTree_2")]
cordl_type! {
    #[il2cpp("IntervalTree", "IntervalTree`2", feature = "IntervalTree+IntervalTree_2")]
    class IntervalTree_2<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::IntervalTree::IIntervalTree_2<TKey, TValue>,
            crate::System::Collections::Generic::IEnumerable_1<crate::IntervalTree::RangeValuePair_2<TKey, TValue>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub root: __il::Gc<crate::IntervalTree::IntervalTreeNode_2<TKey, TValue>>,
            pub items: __il::Gc<crate::System::Collections::Generic::List_1<crate::IntervalTree::RangeValuePair_2<TKey, TValue>>>,
            pub comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>,
            pub isInSync: bool,
        }
        methods {
            inst fn Add(from: TKey, to: TKey, value: TValue);
            inst fn Clear();
            inst fn GetClosestNextValueTo(key: TKey) -> TValue;
            inst fn GetClosestPrevValueTo(key: TKey) -> TValue;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::IntervalTree::RangeValuePair_2<TKey, TValue>>>;
            ctor fn New_0();
            ctor fn New_IComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>);
            inst fn QueryWithCount(from: TKey, to: TKey) -> __il::Gc<crate::System::Collections::Generic::List_1<TValue>>;
            inst fn Query_TKey0(value: TKey) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>> = "Query";
            inst fn Query_TKey1(from: TKey, to: TKey) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>> = "Query";
            inst fn Rebuild();
            inst fn Remove_IEnumerable_1_1(items: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>) = "Remove";
            inst fn Remove_TValue0(value: TValue) = "Remove";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Max() -> TKey;
            inst fn get_Min() -> TKey;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>;
        }
    }
}
