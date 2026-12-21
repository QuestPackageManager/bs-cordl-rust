use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlArrayAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlArrayAttribute", feature = "System+Xml+Serialization+XmlArrayAttribute")]
    class XmlArrayAttribute: crate::System::Attribute {
        fields {
            pub elementName: __il::Gc<__il::Il2CppString>,
            pub form: crate::System::Xml::Schema::XmlSchemaForm,
            pub isNullable: bool,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub order: i32,
        }
        methods {
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn get_ElementName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Form() -> crate::System::Xml::Schema::XmlSchemaForm;
            inst fn get_IsNullable() -> bool;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Order() -> i32;
        }
    }
}
