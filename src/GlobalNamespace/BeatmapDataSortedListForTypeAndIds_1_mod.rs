use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataSortedListForTypeAndIds_1")]
cordl_type! {
    #[il2cpp("", "BeatmapDataSortedListForTypeAndIds`1", feature = "BeatmapDataSortedListForTypeAndIds_1")]
    class BeatmapDataSortedListForTypeAndIds_1<TBase>: __il::Il2CppObject {
        fields {
            pub _items: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::System::Type>, i32>, __il::Gc<crate::GlobalNamespace::ISortedList_1<TBase>>>>,
            pub _sortedListsDataProcessors: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::GlobalNamespace::ISortedListItemProcessor_1<TBase>>>>,
            pub _itemToNodeMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TBase, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<TBase>>>>,
        }
        methods {
            inst fn GetCount<T>(typeIdentifier: i32) -> i32;
            inst fn GetItems<T>(typeIdentifier: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            inst fn GetList(_cordl_type: __il::Gc<crate::System::Type>, typeIdentifier: i32) -> __il::Gc<crate::GlobalNamespace::ISortedList_1<TBase>>;
            inst fn InsertItem(item: TBase) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<TBase>>;
            ctor fn New();
            inst fn RemoveItem(item: TBase);
            inst fn RemoveList(_cordl_type: __il::Gc<crate::System::Type>, typeIdentifier: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_sortedListHeads() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::LinkedListNode_1<TBase>>>>;
        }
    }
}
