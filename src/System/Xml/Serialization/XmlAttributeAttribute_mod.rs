use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlAttributeAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlAttributeAttribute", feature = "System+Xml+Serialization+XmlAttributeAttribute")]
    class XmlAttributeAttribute: crate::System::Attribute {
        fields {
            pub attributeName: __il::Gc<__il::Il2CppString>,
            pub dataType: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub form: crate::System::Xml::Schema::XmlSchemaForm,
            pub ns: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            ctor fn New(attributeName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(attributeName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_AttributeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DataType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Form() -> crate::System::Xml::Schema::XmlSchemaForm;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn set_DataType(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
