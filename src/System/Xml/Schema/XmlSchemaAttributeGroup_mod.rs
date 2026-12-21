use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaAttributeGroup")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaAttributeGroup", feature = "System+Xml+Schema+XmlSchemaAttributeGroup")]
    class XmlSchemaAttributeGroup: crate::System::Xml::Schema::XmlSchemaAnnotated {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub anyAttribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>,
            pub qname: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub redefined: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>,
            pub attributeUses: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub attributeWildcard: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>,
            pub selfReferenceCount: i32,
        }
        methods {
            virtual(13) fn Clone() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            ctor fn New();
            inst fn SetQualifiedName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn _ctor() = ".ctor";
            inst fn get_AnyAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            inst fn get_AttributeUses() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_AttributeWildcard() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            inst fn get_Attributes() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_NameAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_QualifiedName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_Redefined() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>;
            inst fn get_RedefinedAttributeGroup() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>;
            inst fn get_SelfReferenceCount() -> i32;
            inst fn set_AnyAttribute(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>);
            inst fn set_AttributeWildcard(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            virtual(12) fn set_NameAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Redefined(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>);
            inst fn set_SelfReferenceCount(value: i32);
        }
    }
}
