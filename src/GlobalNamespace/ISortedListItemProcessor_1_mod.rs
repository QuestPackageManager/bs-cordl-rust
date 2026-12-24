use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISortedListItemProcessor_1")]
cordl_type! {
    #[il2cpp("", "ISortedListItemProcessor`1", feature = "ISortedListItemProcessor_1")]
    interface ISortedListItemProcessor_1<T>, contract = ISortedListItemProcessor_1_Methods {
        methods {
            virtual(1) fn ProcessBeforeDeleteData(nodeToDelete: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
            virtual(0) fn ProcessInsertedData(insertedNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
        }
    }
}
