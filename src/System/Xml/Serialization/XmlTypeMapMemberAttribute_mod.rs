use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTypeMapMemberAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTypeMapMemberAttribute", feature = "System+Xml+Serialization+XmlTypeMapMemberAttribute")]
    class XmlTypeMapMemberAttribute: crate::System::Xml::Serialization::XmlTypeMapMember {
        fields {
            pub _attributeName: __il::Gc<__il::Il2CppString>,
            pub _namespace: __il::Gc<__il::Il2CppString>,
            pub _form: crate::System::Xml::Schema::XmlSchemaForm,
            pub _mappedType: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_AttributeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MappedType() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn set_AttributeName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Form(value: crate::System::Xml::Schema::XmlSchemaForm);
            inst fn set_MappedType(value: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>);
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
