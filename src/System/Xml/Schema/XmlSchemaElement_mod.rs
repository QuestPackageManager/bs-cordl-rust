use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaElement")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaElement", feature = "System+Xml+Schema+XmlSchemaElement")]
    class XmlSchemaElement: crate::System::Xml::Schema::XmlSchemaParticle, fields_at = 0x74 {
        fields {
            pub isAbstract: bool,
            pub hasAbstractAttribute: bool,
            pub isNillable: bool,
            pub hasNillableAttribute: bool,
            pub isLocalTypeDerivationChecked: bool,
            pub block: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub _cordl_final: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub form: crate::System::Xml::Schema::XmlSchemaForm,
            pub defaultValue: __il::Gc<__il::Il2CppString>,
            pub fixedValue: __il::Gc<__il::Il2CppString>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub refName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub substitutionGroup: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub typeName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub _cordl_type: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>,
            pub qualifiedName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub elementType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>,
            pub blockResolved: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub finalResolved: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub constraints: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub elementDecl: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>,
        }
        methods {
            virtual(13) fn Clone_0() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject> = "Clone";
            inst fn Clone_XmlSchema1(parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject> = "Clone";
            ctor fn New();
            inst fn SetBlockResolved(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn SetElementType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            inst fn SetFinalResolved(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn SetQualifiedName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn _ctor() = ".ctor";
            inst fn get_Block() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            inst fn get_BlockResolved() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            inst fn get_Constraints() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn get_DefaultValue() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ElementDecl() -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            inst fn get_ElementSchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            inst fn get_Final() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            inst fn get_FinalResolved() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            inst fn get_FixedValue() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Form() -> crate::System::Xml::Schema::XmlSchemaForm;
            inst fn get_HasAbstractAttribute() -> bool;
            inst fn get_HasConstraints() -> bool;
            inst fn get_HasNillableAttribute() -> bool;
            inst fn get_IsAbstract() -> bool;
            inst fn get_IsLocalTypeDerivationChecked() -> bool;
            inst fn get_IsNillable() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_NameAttribute() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn get_NameString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_QualifiedName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_RefName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_SchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            inst fn get_SchemaTypeName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_SubstitutionGroup() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn set_Block(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn set_DefaultValue(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ElementDecl(value: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>);
            inst fn set_Final(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn set_FixedValue(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Form(value: crate::System::Xml::Schema::XmlSchemaForm);
            inst fn set_IsAbstract(value: bool);
            inst fn set_IsLocalTypeDerivationChecked(value: bool);
            inst fn set_IsNillable(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            virtual(12) fn set_NameAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_RefName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn set_SchemaType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            inst fn set_SchemaTypeName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn set_SubstitutionGroup(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
        }
    }
}
