use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ContractNamespaceAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ContractNamespaceAttribute", feature = "System+Runtime+Serialization+ContractNamespaceAttribute")]
    class ContractNamespaceAttribute: crate::System::Attribute {
        fields {
            pub clrNamespace: __il::Gc<__il::Il2CppString>,
            pub contractNamespace: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn get_ClrNamespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ContractNamespace() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
