use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlParserContext")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlParserContext", feature = "System+Xml+XmlParserContext")]
    class XmlParserContext: __il::Il2CppObject {
        fields {
            pub _nt: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub _nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
            pub _docTypeName: __il::Gc<__il::Il2CppString>,
            pub _pubId: __il::Gc<__il::Il2CppString>,
            pub _sysId: __il::Gc<__il::Il2CppString>,
            pub _internalSubset: __il::Gc<__il::Il2CppString>,
            pub _xmlLang: __il::Gc<__il::Il2CppString>,
            pub _xmlSpace: crate::System::Xml::XmlSpace,
            pub _baseURI: __il::Gc<__il::Il2CppString>,
            pub _encoding: __il::Gc<crate::System::Text::Encoding>,
        }
        methods {
            ctor fn New_Il2CppString_Il2CppString_Il2CppString_Il2CppString_Il2CppString_XmlSpace1(nt: __il::Gc<crate::System::Xml::XmlNameTable>, nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, docTypeName: __il::Gc<__il::Il2CppString>, pubId: __il::Gc<__il::Il2CppString>, sysId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>, baseURI: __il::Gc<__il::Il2CppString>, xmlLang: __il::Gc<__il::Il2CppString>, xmlSpace: crate::System::Xml::XmlSpace);
            ctor fn New_Il2CppString_Il2CppString_Il2CppString_Il2CppString_Il2CppString_XmlSpace_Encoding2(nt: __il::Gc<crate::System::Xml::XmlNameTable>, nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, docTypeName: __il::Gc<__il::Il2CppString>, pubId: __il::Gc<__il::Il2CppString>, sysId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>, baseURI: __il::Gc<__il::Il2CppString>, xmlLang: __il::Gc<__il::Il2CppString>, xmlSpace: crate::System::Xml::XmlSpace, enc: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_XmlSpace0(nt: __il::Gc<crate::System::Xml::XmlNameTable>, nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, xmlLang: __il::Gc<__il::Il2CppString>, xmlSpace: crate::System::Xml::XmlSpace);
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString_Il2CppString_Il2CppString_XmlSpace1(nt: __il::Gc<crate::System::Xml::XmlNameTable>, nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, docTypeName: __il::Gc<__il::Il2CppString>, pubId: __il::Gc<__il::Il2CppString>, sysId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>, baseURI: __il::Gc<__il::Il2CppString>, xmlLang: __il::Gc<__il::Il2CppString>, xmlSpace: crate::System::Xml::XmlSpace) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString_Il2CppString_Il2CppString_XmlSpace_Encoding2(nt: __il::Gc<crate::System::Xml::XmlNameTable>, nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, docTypeName: __il::Gc<__il::Il2CppString>, pubId: __il::Gc<__il::Il2CppString>, sysId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>, baseURI: __il::Gc<__il::Il2CppString>, xmlLang: __il::Gc<__il::Il2CppString>, xmlSpace: crate::System::Xml::XmlSpace, enc: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_XmlSpace0(nt: __il::Gc<crate::System::Xml::XmlNameTable>, nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, xmlLang: __il::Gc<__il::Il2CppString>, xmlSpace: crate::System::Xml::XmlSpace) = ".ctor";
            inst fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DocTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Encoding() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn get_HasDtdInfo() -> bool;
            inst fn get_InternalSubset() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            inst fn get_NamespaceManager() -> __il::Gc<crate::System::Xml::XmlNamespaceManager>;
            inst fn get_PublicId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SystemId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
