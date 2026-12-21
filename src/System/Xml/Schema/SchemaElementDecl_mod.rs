use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaElementDecl")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaElementDecl", feature = "System+Xml+Schema+SchemaElementDecl")]
    class SchemaElementDecl: crate::System::Xml::Schema::SchemaDeclBase {
        implements {
            crate::System::Xml::IDtdAttributeListInfo,
        }
        fields {
            pub attdefs: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaAttDef>>>,
            pub defaultAttdefs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Xml::IDtdDefaultAttributeInfo>>>,
            pub isIdDeclared: bool,
            pub hasNonCDataAttribute: bool,
            pub isAbstract: bool,
            pub isNillable: bool,
            pub hasRequiredAttribute: bool,
            pub isNotationDeclared: bool,
            pub prohibitedAttributes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::XmlQualifiedName>>>,
            pub contentValidator: __il::Gc<crate::System::Xml::Schema::ContentValidator>,
            pub anyAttribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>,
            pub block: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub constraints: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::CompiledIdentityConstraint>>>,
            pub schemaElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>,
        }
        methods {
            inst fn AddAttDef(attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>);
            inst fn CheckAttributes(presence: __il::Gc<crate::System::Collections::Hashtable>, standalone: bool);
            inst fn Clone() -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            static fn CreateAnyTypeElementDecl() -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            inst fn GetAttDef(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::SchemaAttDef>;
            ctor fn New_0();
            ctor fn New_XmlQualifiedName_Il2CppString2(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, prefix: __il::Gc<__il::Il2CppString>);
            ctor fn New_XmlSchemaDatatype1(dtype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>);
            inst fn System_Xml_IDtdAttributeListInfo_LookupAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::IDtdAttributeInfo> = "System.Xml.IDtdAttributeListInfo.LookupAttribute";
            inst fn System_Xml_IDtdAttributeListInfo_LookupDefaultAttributes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Xml::IDtdDefaultAttributeInfo>>> = "System.Xml.IDtdAttributeListInfo.LookupDefaultAttributes";
            inst fn System_Xml_IDtdAttributeListInfo_get_HasNonCDataAttributes() -> bool = "System.Xml.IDtdAttributeListInfo.get_HasNonCDataAttributes";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlQualifiedName_Il2CppString2(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, prefix: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_XmlSchemaDatatype1(dtype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) = ".ctor";
            inst fn get_AnyAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            inst fn get_AttDefs() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaAttDef>>>;
            inst fn get_Block() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            inst fn get_Constraints() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::CompiledIdentityConstraint>>>;
            inst fn get_ContentValidator() -> __il::Gc<crate::System::Xml::Schema::ContentValidator>;
            inst fn get_DefaultAttDefs() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Xml::IDtdDefaultAttributeInfo>>>;
            inst fn get_HasDefaultAttribute() -> bool;
            inst fn get_HasNonCDataAttribute() -> bool;
            inst fn get_HasRequiredAttribute() -> bool;
            inst fn get_IsAbstract() -> bool;
            inst fn get_IsIdDeclared() -> bool;
            inst fn get_IsNillable() -> bool;
            inst fn get_IsNotationDeclared() -> bool;
            inst fn get_ProhibitedAttributes() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::XmlQualifiedName>>>;
            inst fn get_SchemaElement() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn set_AnyAttribute(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>);
            inst fn set_Block(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn set_Constraints(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::CompiledIdentityConstraint>>>);
            inst fn set_ContentValidator(value: __il::Gc<crate::System::Xml::Schema::ContentValidator>);
            inst fn set_HasNonCDataAttribute(value: bool);
            inst fn set_IsAbstract(value: bool);
            inst fn set_IsIdDeclared(value: bool);
            inst fn set_IsNillable(value: bool);
            inst fn set_IsNotationDeclared(value: bool);
            inst fn set_SchemaElement(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>);
        }
    }
}
