use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SortedList_2")]
cordl_type! {
    #[il2cpp("", "SortedList`2", feature = "SortedList_2")]
    class SortedList_2<T, TBase>: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ISortedList_1<TBase>,
        }
        fields {
            pub _items: __il::Gc<crate::System::Collections::Generic::LinkedList_1<TBase>>,
            pub _sortedListDataProcessor: __il::Gc<crate::GlobalNamespace::ISortedListItemProcessor_1<TBase>>,
            pub _lastUsedNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<TBase>>,
        }
        methods {
            inst fn InsertInternal(newItem: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<TBase>>);
            inst fn Insert_LinkedListNode_1_1(newNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<TBase>>) = "Insert";
            inst fn Insert_TBase0(newItem: TBase) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<TBase>> = "Insert";
            ctor fn New(sortedListDataProcessor: __il::Gc<crate::GlobalNamespace::ISortedListItemProcessor_1<TBase>>);
            inst fn Remove(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<TBase>>);
            inst fn TouchLastUsedNode(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<TBase>>);
            inst fn _ctor(sortedListDataProcessor: __il::Gc<crate::GlobalNamespace::ISortedListItemProcessor_1<TBase>>) = ".ctor";
            inst fn get_count() -> i32;
            inst fn get_items() -> __il::Gc<crate::System::Collections::Generic::LinkedList_1<TBase>>;
        }
    }
}
