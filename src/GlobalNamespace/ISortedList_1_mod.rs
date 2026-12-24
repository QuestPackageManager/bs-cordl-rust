use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISortedList_1")]
cordl_type! {
    #[il2cpp("", "ISortedList`1", feature = "ISortedList_1")]
    interface ISortedList_1<T>, contract = ISortedList_1_Methods {
        methods {
            virtual(3) fn Insert_LinkedListNode_1_1(newNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>) = "Insert";
            virtual(2) fn Insert_T0(newItem: T) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>> = "Insert";
            virtual(4) fn Remove(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
            virtual(5) fn TouchLastUsedNode(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
            virtual(0) fn get_count() -> i32;
            virtual(1) fn get_items() -> __il::Gc<crate::System::Collections::Generic::LinkedList_1<T>>;
        }
    }
}
