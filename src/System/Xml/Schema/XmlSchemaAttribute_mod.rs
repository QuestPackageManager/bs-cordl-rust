use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaAttribute", feature = "System+Xml+Schema+XmlSchemaAttribute")]
    class XmlSchemaAttribute: crate::System::Xml::Schema::XmlSchemaAnnotated {
        fields {
            pub defaultValue: __il::Gc<__il::Il2CppString>,
            pub fixedValue: __il::Gc<__il::Il2CppString>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub form: crate::System::Xml::Schema::XmlSchemaForm,
            pub _cordl_use: crate::System::Xml::Schema::XmlSchemaUse,
            pub refName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub typeName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub qualifiedName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub _cordl_type: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>,
            pub attributeType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>,
            pub attDef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>,
        }
        methods {
            virtual(13) fn Clone() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            ctor fn New();
            inst fn SetAttributeType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn SetQualifiedName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn _ctor() = ".ctor";
            inst fn get_AttDef() -> __il::Gc<crate::System::Xml::Schema::SchemaAttDef>;
            inst fn get_AttributeSchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn get_Datatype() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            inst fn get_DefaultValue() -> __il::Gc<__il::Il2CppString>;
            inst fn get_FixedValue() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Form() -> crate::System::Xml::Schema::XmlSchemaForm;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_NameAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_QualifiedName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_RefName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_SchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn get_SchemaTypeName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_Use() -> crate::System::Xml::Schema::XmlSchemaUse;
            inst fn set_AttDef(value: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>);
            inst fn set_DefaultValue(value: __il::Gc<__il::Il2CppString>);
            inst fn set_FixedValue(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Form(value: crate::System::Xml::Schema::XmlSchemaForm);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            virtual(12) fn set_NameAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_RefName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn set_SchemaType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn set_SchemaTypeName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn set_Use(value: crate::System::Xml::Schema::XmlSchemaUse);
        }
    }
}
