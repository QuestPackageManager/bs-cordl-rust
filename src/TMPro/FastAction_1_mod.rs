use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+FastAction_1")]
cordl_type! {
    #[il2cpp("TMPro", "FastAction`1", feature = "TMPro+FastAction_1")]
    class FastAction_1<A>: __il::Il2CppObject {
        fields {
            pub delegates: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::System::Action_1<A>>>>,
            pub lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Action_1<A>>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action_1<A>>>>>>,
        }
        methods {
            inst fn Add(rhs: __il::Gc<crate::System::Action_1<A>>);
            inst fn Call(a: A);
            ctor fn New();
            inst fn Remove(rhs: __il::Gc<crate::System::Action_1<A>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
