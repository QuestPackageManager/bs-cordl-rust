use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FastAction_2")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "FastAction`2", feature = "UnityEngine+TextCore+Text+FastAction_2")]
    class FastAction_2<A, B>: __il::Il2CppObject {
        fields {
            pub delegates: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::System::Action_2<A, B>>>>,
            pub lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Action_2<A, B>>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action_2<A, B>>>>>>,
        }
        methods {
            inst fn Call(a: A, b: B);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
