use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+FastAction_3")]
cordl_type! {
    #[il2cpp("TMPro", "FastAction`3", feature = "TMPro+FastAction_3")]
    class FastAction_3<A, B, C>: __il::Il2CppObject {
        fields {
            pub delegates: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::System::Action_3<A, B, C>>>>,
            pub lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Action_3<A, B, C>>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action_3<A, B, C>>>>>>,
        }
        methods {
            inst fn Add(rhs: __il::Gc<crate::System::Action_3<A, B, C>>);
            inst fn Call(a: A, b: B, c: C);
            ctor fn New();
            inst fn Remove(rhs: __il::Gc<crate::System::Action_3<A, B, C>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
