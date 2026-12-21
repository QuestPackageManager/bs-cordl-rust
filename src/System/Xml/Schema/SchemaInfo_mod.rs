use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaInfo")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaInfo", feature = "System+Xml+Schema+SchemaInfo")]
    class SchemaInfo: __il::Il2CppObject {
        implements {
            crate::System::Xml::IDtdInfo,
        }
        fields {
            pub elementDecls: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>>>,
            pub undeclaredElementDecls: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>>>,
            pub generalEntities: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaEntity>>>,
            pub parameterEntities: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaEntity>>>,
            pub docTypeName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub internalDtdSubset: __il::Gc<__il::Il2CppString>,
            pub hasNonCDataAttributes: bool,
            pub hasDefaultAttributes: bool,
            pub targetNamespaces: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, bool>>,
            pub attributeDecls: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaAttDef>>>,
            pub errorCount: i32,
            pub schemaType: crate::System::Xml::Schema::SchemaType,
            pub elementDeclsByType: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>>>,
            pub notations: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Xml::Schema::SchemaNotation>>>,
        }
        methods {
            inst fn Add(sinfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>, eventhandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            inst fn Contains(ns: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Finish();
            inst fn GetAttributeXdr(ed: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>, qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::SchemaAttDef>;
            inst fn GetAttributeXsd_ByRefMut1(ed: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>, qname: __il::Gc<crate::System::Xml::XmlQualifiedName>, skip: __il::ByRefMut<bool>) -> __il::Gc<crate::System::Xml::Schema::SchemaAttDef> = "GetAttributeXsd";
            inst fn GetAttributeXsd_XmlSchemaObject_ByRefMut0(ed: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>, qname: __il::Gc<crate::System::Xml::XmlQualifiedName>, partialValidationType: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, attributeMatchState: __il::ByRefMut<crate::System::Xml::Schema::AttributeMatchState>) -> __il::Gc<crate::System::Xml::Schema::SchemaAttDef> = "GetAttributeXsd";
            inst fn GetElement(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn GetElementDecl(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            inst fn GetTypeDecl(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            inst fn HasSchema(ns: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn System_Xml_IDtdInfo_LookupAttributeList(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::IDtdAttributeListInfo> = "System.Xml.IDtdInfo.LookupAttributeList";
            inst fn System_Xml_IDtdInfo_LookupEntity(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::IDtdEntityInfo> = "System.Xml.IDtdInfo.LookupEntity";
            inst fn System_Xml_IDtdInfo_get_HasDefaultAttributes() -> bool = "System.Xml.IDtdInfo.get_HasDefaultAttributes";
            inst fn System_Xml_IDtdInfo_get_HasNonCDataAttributes() -> bool = "System.Xml.IDtdInfo.get_HasNonCDataAttributes";
            inst fn System_Xml_IDtdInfo_get_InternalDtdSubset() -> __il::Gc<__il::Il2CppString> = "System.Xml.IDtdInfo.get_InternalDtdSubset";
            inst fn System_Xml_IDtdInfo_get_Name() -> __il::Gc<crate::System::Xml::XmlQualifiedName> = "System.Xml.IDtdInfo.get_Name";
            inst fn _ctor() = ".ctor";
            inst fn get_AttributeDecls() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaAttDef>>>;
            inst fn get_DocTypeName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_ElementDecls() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>>>;
            inst fn get_ElementDeclsByType() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>>>;
            inst fn get_ErrorCount() -> i32;
            inst fn get_GeneralEntities() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaEntity>>>;
            inst fn get_Notations() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Xml::Schema::SchemaNotation>>>;
            inst fn get_ParameterEntities() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaEntity>>>;
            inst fn get_SchemaType() -> crate::System::Xml::Schema::SchemaType;
            inst fn get_TargetNamespaces() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, bool>>;
            inst fn get_UndeclaredElementDecls() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>>>;
            inst fn set_DocTypeName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn set_ErrorCount(value: i32);
            inst fn set_InternalDtdSubset(value: __il::Gc<__il::Il2CppString>);
            inst fn set_SchemaType(value: crate::System::Xml::Schema::SchemaType);
        }
    }
}
