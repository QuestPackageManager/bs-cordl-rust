use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DataContractAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DataContractAttribute", feature = "System+Runtime+Serialization+DataContractAttribute")]
    class DataContractAttribute: crate::System::Attribute {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub isNameSetExplicitly: bool,
            pub isNamespaceSetExplicitly: bool,
            pub isReference: bool,
            pub isReferenceSetExplicitly: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_IsNameSetExplicitly() -> bool;
            inst fn get_IsNamespaceSetExplicitly() -> bool;
            inst fn get_IsReference() -> bool;
            inst fn get_IsReferenceSetExplicitly() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
