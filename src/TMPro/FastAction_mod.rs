use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+FastAction")]
cordl_type! {
    #[il2cpp("TMPro", "FastAction", feature = "TMPro+FastAction")]
    class FastAction: __il::Il2CppObject {
        fields {
            pub delegates: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::System::Action>>>,
            pub lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Action>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action>>>>>,
        }
        methods {
            inst fn Add(rhs: __il::Gc<crate::System::Action>);
            inst fn Call();
            ctor fn New();
            inst fn Remove(rhs: __il::Gc<crate::System::Action>);
            inst fn _ctor() = ".ctor";
        }
    }
}
