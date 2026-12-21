use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTypeAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTypeAttribute", feature = "System+Xml+Serialization+XmlTypeAttribute")]
    class XmlTypeAttribute: crate::System::Attribute {
        fields {
            pub includeInSchema: bool,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub typeName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn get_IncludeInSchema() -> bool;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
