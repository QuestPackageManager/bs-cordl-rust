use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IntervalTree+IIntervalTree_2")]
cordl_type! {
    #[il2cpp("IntervalTree", "IIntervalTree`2", feature = "IntervalTree+IIntervalTree_2")]
    interface IIntervalTree_2<TKey, TValue>, contract = IIntervalTree_2_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::IntervalTree::RangeValuePair_2<TKey, TValue>>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(5) fn Add(from: TKey, to: TKey, value: TValue);
            virtual(8) fn Clear();
            virtual(4) fn QueryWithCount(from: TKey, to: TKey) -> __il::Gc<crate::System::Collections::Generic::List_1<TValue>>;
            virtual(2) fn Query_TKey0(value: TKey) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>> = "Query";
            virtual(3) fn Query_TKey1(from: TKey, to: TKey) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>> = "Query";
            virtual(7) fn Remove_IEnumerable_1_1(items: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>) = "Remove";
            virtual(6) fn Remove_TValue0(item: TValue) = "Remove";
            virtual(1) fn get_Count() -> i32;
            virtual(0) fn get_Values() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>;
        }
    }
}
