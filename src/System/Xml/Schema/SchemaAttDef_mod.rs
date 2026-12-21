use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaAttDef")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaAttDef", feature = "System+Xml+Schema+SchemaAttDef")]
    class SchemaAttDef: crate::System::Xml::Schema::SchemaDeclBase {
        implements {
            crate::System::Xml::IDtdAttributeInfo,
            crate::System::Xml::IDtdDefaultAttributeInfo,
        }
        fields {
            pub defExpanded: __il::Gc<__il::Il2CppString>,
            pub lineNum: i32,
            pub linePos: i32,
            pub valueLineNum: i32,
            pub valueLinePos: i32,
            pub reserved: crate::System::Xml::Schema::SchemaAttDef_Reserve,
            pub defaultValueChecked: bool,
            pub schemaAttribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+SchemaAttDef+Reserve")]
            pub Reserve = crate::System::Xml::Schema::SchemaAttDef_Reserve;
        }
        methods {
            inst fn CheckXmlSpace(validationEventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>);
            inst fn Clone() -> __il::Gc<crate::System::Xml::Schema::SchemaAttDef>;
            ctor fn New_2();
            ctor fn New_XmlQualifiedName1(name: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            ctor fn New_XmlQualifiedName_Il2CppString0(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, prefix: __il::Gc<__il::Il2CppString>);
            inst fn System_Xml_IDtdAttributeInfo_get_IsDeclaredInExternal() -> bool = "System.Xml.IDtdAttributeInfo.get_IsDeclaredInExternal";
            inst fn System_Xml_IDtdAttributeInfo_get_IsNonCDataType() -> bool = "System.Xml.IDtdAttributeInfo.get_IsNonCDataType";
            inst fn System_Xml_IDtdAttributeInfo_get_IsXmlAttribute() -> bool = "System.Xml.IDtdAttributeInfo.get_IsXmlAttribute";
            inst fn System_Xml_IDtdAttributeInfo_get_LineNumber() -> i32 = "System.Xml.IDtdAttributeInfo.get_LineNumber";
            inst fn System_Xml_IDtdAttributeInfo_get_LinePosition() -> i32 = "System.Xml.IDtdAttributeInfo.get_LinePosition";
            inst fn System_Xml_IDtdAttributeInfo_get_LocalName() -> __il::Gc<__il::Il2CppString> = "System.Xml.IDtdAttributeInfo.get_LocalName";
            inst fn System_Xml_IDtdAttributeInfo_get_Prefix() -> __il::Gc<__il::Il2CppString> = "System.Xml.IDtdAttributeInfo.get_Prefix";
            inst fn System_Xml_IDtdDefaultAttributeInfo_get_DefaultValueExpanded() -> __il::Gc<__il::Il2CppString> = "System.Xml.IDtdDefaultAttributeInfo.get_DefaultValueExpanded";
            inst fn System_Xml_IDtdDefaultAttributeInfo_get_DefaultValueTyped() -> __il::Gc<__il::Il2CppObject> = "System.Xml.IDtdDefaultAttributeInfo.get_DefaultValueTyped";
            inst fn System_Xml_IDtdDefaultAttributeInfo_get_ValueLineNumber() -> i32 = "System.Xml.IDtdDefaultAttributeInfo.get_ValueLineNumber";
            inst fn System_Xml_IDtdDefaultAttributeInfo_get_ValueLinePosition() -> i32 = "System.Xml.IDtdDefaultAttributeInfo.get_ValueLinePosition";
            inst fn _ctor_2() = ".ctor";
            inst fn _ctor_XmlQualifiedName1(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) = ".ctor";
            inst fn _ctor_XmlQualifiedName_Il2CppString0(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, prefix: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_DefaultValueChecked() -> bool;
            inst fn get_DefaultValueExpanded() -> __il::Gc<__il::Il2CppString>;
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            inst fn get_Reserved() -> crate::System::Xml::Schema::SchemaAttDef_Reserve;
            inst fn get_SchemaAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>;
            inst fn get_TokenizedType() -> crate::System::Xml::XmlTokenizedType;
            inst fn get_ValueLineNumber() -> i32;
            inst fn get_ValueLinePosition() -> i32;
            inst fn set_DefaultValueExpanded(value: __il::Gc<__il::Il2CppString>);
            inst fn set_LineNumber(value: i32);
            inst fn set_LinePosition(value: i32);
            inst fn set_Reserved(value: crate::System::Xml::Schema::SchemaAttDef_Reserve);
            inst fn set_SchemaAttribute(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>);
            inst fn set_TokenizedType(value: crate::System::Xml::XmlTokenizedType);
            inst fn set_ValueLineNumber(value: i32);
            inst fn set_ValueLinePosition(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaAttDef+Reserve")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaAttDef/Reserve")]
    enum SchemaAttDef_Reserve: i32 {
        None = 0i32,
        XmlLang = 2i32,
        XmlSpace = 1i32,
    }
}
