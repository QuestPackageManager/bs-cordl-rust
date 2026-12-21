use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+LinkedListNode_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "LinkedListNode`1", feature = "System+Collections+Generic+LinkedListNode_1")]
    class LinkedListNode_1<T>: __il::Il2CppObject {
        fields {
            pub list: __il::Gc<crate::System::Collections::Generic::LinkedList_1<T>>,
            pub next: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>,
            pub prev: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>,
            pub item: T,
        }
        methods {
            inst fn Invalidate();
            ctor fn New_LinkedList_1_T1(list: __il::Gc<crate::System::Collections::Generic::LinkedList_1<T>>, value: T);
            ctor fn New_T0(value: T);
            inst fn _ctor_LinkedList_1_T1(list: __il::Gc<crate::System::Collections::Generic::LinkedList_1<T>>, value: T) = ".ctor";
            inst fn _ctor_T0(value: T) = ".ctor";
            inst fn get_List() -> __il::Gc<crate::System::Collections::Generic::LinkedList_1<T>>;
            inst fn get_Next() -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>;
            inst fn get_Previous() -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>;
            inst fn get_Value() -> T;
            inst fn set_Value(value: T);
        }
    }
}
