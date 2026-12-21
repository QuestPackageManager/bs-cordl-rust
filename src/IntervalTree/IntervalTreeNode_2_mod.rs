use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IntervalTree+IntervalTreeNode_2")]
cordl_type! {
    #[il2cpp("IntervalTree", "IntervalTreeNode`2", feature = "IntervalTree+IntervalTreeNode_2")]
    class IntervalTreeNode_2<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<crate::IntervalTree::RangeValuePair_2<TKey, TValue>>,
        }
        fields {
            pub center: TKey,
            pub leftNode: __il::Gc<crate::IntervalTree::IntervalTreeNode_2<TKey, TValue>>,
            pub rightNode: __il::Gc<crate::IntervalTree::IntervalTreeNode_2<TKey, TValue>>,
            pub items: __il::Gc<__il::Il2CppArray<crate::IntervalTree::RangeValuePair_2<TKey, TValue>>>,
            pub comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>,
        }
        methods {
            inst fn GetClosestNodeTo(key: TKey) -> __il::Gc<crate::IntervalTree::IntervalTreeNode_2<TKey, TValue>>;
            ctor fn New_IComparer_1_0(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>);
            ctor fn New_IList_1_IComparer_1_1(items: __il::Gc<crate::System::Collections::Generic::IList_1<crate::IntervalTree::RangeValuePair_2<TKey, TValue>>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>);
            inst fn QueryClosestPrev(value: TKey) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>;
            inst fn Query_TKey0(value: TKey) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>> = "Query";
            inst fn Query_TKey1(from: TKey, to: TKey) -> __il::Gc<crate::System::Collections::Generic::List_1<TValue>> = "Query";
            inst fn System_Collections_Generic_IComparer_IntervalTree_RangeValuePair_TKey_TValue___Compare(x: crate::IntervalTree::RangeValuePair_2<TKey, TValue>, y: crate::IntervalTree::RangeValuePair_2<TKey, TValue>) -> i32 = "System.Collections.Generic.IComparer<IntervalTree.RangeValuePair<TKey,TValue>>.Compare";
            inst fn _ctor_IComparer_1_0(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>) = ".ctor";
            inst fn _ctor_IList_1_IComparer_1_1(items: __il::Gc<crate::System::Collections::Generic::IList_1<crate::IntervalTree::RangeValuePair_2<TKey, TValue>>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>) = ".ctor";
            inst fn get_Max() -> TKey;
            inst fn get_Min() -> TKey;
        }
    }
}
