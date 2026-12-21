use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+TypeEntry")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "TypeEntry", feature = "System+Runtime+Remoting+TypeEntry")]
    class TypeEntry: __il::Il2CppObject {
        fields {
            pub assembly_name: __il::Gc<__il::Il2CppString>,
            pub type_name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_AssemblyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_AssemblyName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_TypeName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
