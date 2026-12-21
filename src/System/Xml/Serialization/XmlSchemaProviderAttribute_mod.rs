use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSchemaProviderAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSchemaProviderAttribute", feature = "System+Xml+Serialization+XmlSchemaProviderAttribute")]
    class XmlSchemaProviderAttribute: crate::System::Attribute {
        fields {
            pub _methodName: __il::Gc<__il::Il2CppString>,
            pub _isAny: bool,
        }
        methods {
            ctor fn New(methodName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(methodName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_IsAny() -> bool;
            inst fn get_MethodName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_IsAny(value: bool);
        }
    }
}
