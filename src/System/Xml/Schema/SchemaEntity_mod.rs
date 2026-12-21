use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaEntity")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaEntity", feature = "System+Xml+Schema+SchemaEntity")]
    class SchemaEntity: __il::Il2CppObject {
        implements {
            crate::System::Xml::IDtdEntityInfo,
        }
        fields {
            pub qname: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub url: __il::Gc<__il::Il2CppString>,
            pub pubid: __il::Gc<__il::Il2CppString>,
            pub text: __il::Gc<__il::Il2CppString>,
            pub ndata: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub lineNumber: i32,
            pub linePosition: i32,
            pub isParameter: bool,
            pub isExternal: bool,
            pub parsingInProgress: bool,
            pub isDeclaredInExternal: bool,
            pub baseURI: __il::Gc<__il::Il2CppString>,
            pub declaredURI: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn IsPredefinedEntity(n: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>, isParameter: bool);
            inst fn System_Xml_IDtdEntityInfo_get_BaseUriString() -> __il::Gc<__il::Il2CppString> = "System.Xml.IDtdEntityInfo.get_BaseUriString";
            inst fn System_Xml_IDtdEntityInfo_get_DeclaredUriString() -> __il::Gc<__il::Il2CppString> = "System.Xml.IDtdEntityInfo.get_DeclaredUriString";
            inst fn System_Xml_IDtdEntityInfo_get_IsDeclaredInExternal() -> bool = "System.Xml.IDtdEntityInfo.get_IsDeclaredInExternal";
            inst fn System_Xml_IDtdEntityInfo_get_IsExternal() -> bool = "System.Xml.IDtdEntityInfo.get_IsExternal";
            inst fn System_Xml_IDtdEntityInfo_get_IsParameterEntity() -> bool = "System.Xml.IDtdEntityInfo.get_IsParameterEntity";
            inst fn System_Xml_IDtdEntityInfo_get_IsUnparsedEntity() -> bool = "System.Xml.IDtdEntityInfo.get_IsUnparsedEntity";
            inst fn System_Xml_IDtdEntityInfo_get_LineNumber() -> i32 = "System.Xml.IDtdEntityInfo.get_LineNumber";
            inst fn System_Xml_IDtdEntityInfo_get_LinePosition() -> i32 = "System.Xml.IDtdEntityInfo.get_LinePosition";
            inst fn System_Xml_IDtdEntityInfo_get_Name() -> __il::Gc<__il::Il2CppString> = "System.Xml.IDtdEntityInfo.get_Name";
            inst fn System_Xml_IDtdEntityInfo_get_PublicId() -> __il::Gc<__il::Il2CppString> = "System.Xml.IDtdEntityInfo.get_PublicId";
            inst fn System_Xml_IDtdEntityInfo_get_SystemId() -> __il::Gc<__il::Il2CppString> = "System.Xml.IDtdEntityInfo.get_SystemId";
            inst fn System_Xml_IDtdEntityInfo_get_Text() -> __il::Gc<__il::Il2CppString> = "System.Xml.IDtdEntityInfo.get_Text";
            inst fn _ctor(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>, isParameter: bool) = ".ctor";
            inst fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DeclaredInExternal() -> bool;
            inst fn get_DeclaredURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsExternal() -> bool;
            inst fn get_Line() -> i32;
            inst fn get_NData() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_Name() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_ParsingInProgress() -> bool;
            inst fn get_Pos() -> i32;
            inst fn get_Pubid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Url() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BaseURI(value: __il::Gc<__il::Il2CppString>);
            inst fn set_DeclaredInExternal(value: bool);
            inst fn set_DeclaredURI(value: __il::Gc<__il::Il2CppString>);
            inst fn set_IsExternal(value: bool);
            inst fn set_Line(value: i32);
            inst fn set_NData(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn set_ParsingInProgress(value: bool);
            inst fn set_Pos(value: i32);
            inst fn set_Pubid(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Url(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
