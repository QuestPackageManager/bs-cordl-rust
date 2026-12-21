use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+CollectionChangeEventArgs")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "CollectionChangeEventArgs", feature = "System+ComponentModel+CollectionChangeEventArgs")]
    class CollectionChangeEventArgs: crate::System::EventArgs {
        fields {
            pub _Action_k__BackingField: crate::System::ComponentModel::CollectionChangeAction,
            pub _Element_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(action: crate::System::ComponentModel::CollectionChangeAction, element: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(action: crate::System::ComponentModel::CollectionChangeAction, element: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(4) fn get_Action() -> crate::System::ComponentModel::CollectionChangeAction;
            virtual(5) fn get_Element() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
