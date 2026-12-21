use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FastAction")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "FastAction", feature = "UnityEngine+TextCore+Text+FastAction")]
    class FastAction: __il::Il2CppObject {
        fields {
            pub delegates: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::System::Action>>>,
            pub lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Action>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action>>>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
