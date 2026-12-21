use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlArrayItemAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlArrayItemAttribute", feature = "System+Xml+Serialization+XmlArrayItemAttribute")]
    class XmlArrayItemAttribute: crate::System::Attribute {
        fields {
            pub dataType: __il::Gc<__il::Il2CppString>,
            pub elementName: __il::Gc<__il::Il2CppString>,
            pub form: crate::System::Xml::Schema::XmlSchemaForm,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub isNullable: bool,
            pub isNullableSpecified: bool,
            pub nestingLevel: i32,
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn get_DataType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ElementName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Form() -> crate::System::Xml::Schema::XmlSchemaForm;
            inst fn get_IsNullable() -> bool;
            inst fn get_IsNullableSpecified() -> bool;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NestingLevel() -> i32;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
