use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LinkedListExtension")]
cordl_type! {
    #[il2cpp("", "LinkedListExtension", feature = "LinkedListExtension")]
    class LinkedListExtension: __il::Il2CppObject {
        methods {
            static fn Index<T>(searchNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>) -> i32;
        }
    }
}
