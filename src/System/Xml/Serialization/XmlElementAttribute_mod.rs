use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlElementAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlElementAttribute", feature = "System+Xml+Serialization+XmlElementAttribute")]
    class XmlElementAttribute: crate::System::Attribute {
        fields {
            pub dataType: __il::Gc<__il::Il2CppString>,
            pub elementName: __il::Gc<__il::Il2CppString>,
            pub form: crate::System::Xml::Schema::XmlSchemaForm,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub isNullable: bool,
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub order: i32,
        }
        methods {
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            ctor fn New_Il2CppString0(elementName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Type1(elementName: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor_Il2CppString0(elementName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Type1(elementName: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_DataType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ElementName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Form() -> crate::System::Xml::Schema::XmlSchemaForm;
            inst fn get_IsNullable() -> bool;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Order() -> i32;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
