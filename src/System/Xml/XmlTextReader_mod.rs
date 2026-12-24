use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlTextReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReader", feature = "System+Xml+XmlTextReader")]
    class XmlTextReader: crate::System::Xml::XmlReader {
        implements {
            crate::System::Xml::IXmlLineInfo,
            crate::System::Xml::IXmlNamespaceResolver,
        }
        fields {
            pub _cordl_impl: __il::Gc<crate::System::Xml::XmlTextReaderImpl>,
        }
        methods {
            virtual(52) fn Close();
            virtual(40) fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_2(i: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn HasLineInfo() -> bool;
            virtual(56) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(43) fn MoveToAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_2(i: i32) = "MoveToAttribute";
            virtual(48) fn MoveToElement() -> bool;
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            ctor fn New_Il2CppString_Stream_XmlNameTable1(url: __il::Gc<__il::Il2CppString>, input: __il::Gc<crate::System::IO::Stream>, nt: __il::Gc<crate::System::Xml::XmlNameTable>);
            ctor fn New_Stream0(input: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_TextReader2(input: __il::Gc<crate::System::IO::TextReader>);
            ctor fn New_TextReader_XmlNameTable3(input: __il::Gc<crate::System::IO::TextReader>, nt: __il::Gc<crate::System::Xml::XmlNameTable>);
            virtual(50) fn Read() -> bool;
            virtual(49) fn ReadAttributeValue() -> bool;
            virtual(60) fn ReadContentAsBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(61) fn ReadContentAsBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(64) fn ReadString() -> __il::Gc<__il::Il2CppString>;
            virtual(58) fn ResolveEntity();
            virtual(54) fn Skip();
            inst fn System_Xml_IXmlNamespaceResolver_GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>> = "System.Xml.IXmlNamespaceResolver.GetNamespacesInScope";
            inst fn System_Xml_IXmlNamespaceResolver_LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupNamespace";
            inst fn System_Xml_IXmlNamespaceResolver_LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupPrefix";
            inst fn _ctor_Il2CppString_Stream_XmlNameTable1(url: __il::Gc<__il::Il2CppString>, input: __il::Gc<crate::System::IO::Stream>, nt: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            inst fn _ctor_Stream0(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_TextReader2(input: __il::Gc<crate::System::IO::TextReader>) = ".ctor";
            inst fn _ctor_TextReader_XmlNameTable3(input: __il::Gc<crate::System::IO::TextReader>, nt: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            virtual(39) fn get_AttributeCount() -> i32;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(59) fn get_CanReadBinaryContent() -> bool;
            virtual(62) fn get_CanReadValueChunk() -> bool;
            virtual(57) fn get_CanResolveEntity() -> bool;
            virtual(12) fn get_Depth() -> i32;
            virtual(75) fn get_DtdInfo() -> __il::Gc<crate::System::Xml::IDtdInfo>;
            virtual(51) fn get_EOF() -> bool;
            inst fn get_Impl() -> __il::Gc<crate::System::Xml::XmlTextReaderImpl>;
            virtual(15) fn get_IsDefault() -> bool;
            virtual(14) fn get_IsEmptyElement() -> bool;
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            virtual(8) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(55) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(74) fn get_NamespaceManager() -> __il::Gc<crate::System::Xml::XmlNamespaceManager>;
            virtual(9) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespaces() -> bool;
            virtual(6) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Normalization() -> bool;
            virtual(10) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn get_QuoteChar() -> __il::Il2CppChar;
            virtual(53) fn get_ReadState() -> crate::System::Xml::ReadState;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn get_WhitespaceHandling() -> crate::System::Xml::WhitespaceHandling;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
            inst fn set_EntityHandling(value: crate::System::Xml::EntityHandling);
            inst fn set_Normalization(value: bool);
            inst fn set_WhitespaceHandling(value: crate::System::Xml::WhitespaceHandling);
            inst fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
            inst fn set_XmlValidatingReaderCompatibilityMode(value: bool);
        }
    }
}
