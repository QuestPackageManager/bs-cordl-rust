use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+CustomConstantAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "CustomConstantAttribute", feature = "System+Runtime+CompilerServices+CustomConstantAttribute")]
    class CustomConstantAttribute: crate::System::Attribute, contract = CustomConstantAttribute_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(7) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
