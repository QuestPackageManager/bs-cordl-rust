use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+AddingNewEventArgs")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "AddingNewEventArgs", feature = "System+ComponentModel+AddingNewEventArgs")]
    class AddingNewEventArgs: crate::System::EventArgs {
        fields {
            pub _NewObject_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_NewObject() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
