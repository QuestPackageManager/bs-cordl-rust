use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SortedList_1")]
cordl_type! {
    #[il2cpp("", "SortedList`1", feature = "SortedList_1")]
    class SortedList_1<TBase>: crate::GlobalNamespace::SortedList_2<TBase, TBase> {
        methods {
            ctor fn New_0();
            ctor fn New_ISortedListItemProcessor_1_1(sortedListDataProcessor: __il::Gc<crate::GlobalNamespace::ISortedListItemProcessor_1<TBase>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ISortedListItemProcessor_1_1(sortedListDataProcessor: __il::Gc<crate::GlobalNamespace::ISortedListItemProcessor_1<TBase>>) = ".ctor";
        }
    }
}
