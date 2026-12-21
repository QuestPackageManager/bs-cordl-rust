use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FastAction_3")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "FastAction`3", feature = "UnityEngine+TextCore+Text+FastAction_3")]
    class FastAction_3<A, B, C>: __il::Il2CppObject {
        fields {
            pub delegates: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::System::Action_3<A, B, C>>>>,
            pub lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Action_3<A, B, C>>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action_3<A, B, C>>>>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
