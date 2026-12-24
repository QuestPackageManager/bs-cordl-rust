use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDictionaryReader+XmlWrappedReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDictionaryReader/XmlWrappedReader", feature = "System+Xml+XmlDictionaryReader+XmlWrappedReader")]
    class XmlDictionaryReader_XmlWrappedReader: crate::System::Xml::XmlDictionaryReader {
        implements {
            crate::System::Xml::IXmlLineInfo,
        }
        fields {
            pub reader: __il::Gc<crate::System::Xml::XmlReader>,
            pub nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
        }
        methods {
            virtual(52) fn Close();
            virtual(40) fn GetAttribute_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString2(name: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_0(index: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn HasLineInfo() -> bool;
            virtual(70) fn IsStartElement(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(56) fn LookupNamespace(namespaceUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(43) fn MoveToAttribute_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString_Il2CppString2(name: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_0(index: i32) = "MoveToAttribute";
            virtual(48) fn MoveToElement() -> bool;
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlReader>, nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>);
            virtual(50) fn Read() -> bool;
            virtual(49) fn ReadAttributeValue() -> bool;
            virtual(30) fn ReadContentAs(_cordl_type: __il::Gc<crate::System::Type>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(60) fn ReadContentAsBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(61) fn ReadContentAsBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(22) fn ReadContentAsBoolean() -> bool;
            virtual(23) fn ReadContentAsDateTime() -> crate::System::DateTime;
            virtual(26) fn ReadContentAsDecimal() -> crate::System::Decimal;
            virtual(24) fn ReadContentAsDouble() -> f64;
            virtual(25) fn ReadContentAsFloat() -> f32;
            virtual(27) fn ReadContentAsInt() -> i32;
            virtual(28) fn ReadContentAsLong() -> i64;
            virtual(29) fn ReadContentAsString() -> __il::Gc<__il::Il2CppString>;
            virtual(68) fn ReadEndElement();
            virtual(71) fn ReadInnerXml() -> __il::Gc<__il::Il2CppString>;
            virtual(64) fn ReadString() -> __il::Gc<__il::Il2CppString>;
            virtual(63) fn ReadValueChunk(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) -> i32;
            virtual(58) fn ResolveEntity();
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlReader>, nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>) = ".ctor";
            virtual(39) fn get_AttributeCount() -> i32;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(59) fn get_CanReadBinaryContent() -> bool;
            virtual(62) fn get_CanReadValueChunk() -> bool;
            virtual(12) fn get_Depth() -> i32;
            virtual(51) fn get_EOF() -> bool;
            virtual(15) fn get_IsDefault() -> bool;
            virtual(14) fn get_IsEmptyElement() -> bool;
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            virtual(8) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(55) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(9) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(10) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn get_QuoteChar() -> __il::Il2CppChar;
            virtual(53) fn get_ReadState() -> crate::System::Xml::ReadState;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
