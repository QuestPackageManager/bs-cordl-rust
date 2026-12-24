use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlSerializableReader")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlSerializableReader", feature = "System+Runtime+Serialization+XmlSerializableReader")]
    class XmlSerializableReader: crate::System::Xml::XmlReader {
        implements {
            crate::System::Xml::IXmlLineInfo,
            crate::System::Xml::Serialization::IXmlTextParser,
        }
        fields {
            pub xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>,
            pub startDepth: i32,
            pub isRootEmptyElement: bool,
            pub innerReader: __il::Gc<crate::System::Xml::XmlReader>,
        }
        methods {
            inst fn BeginRead(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            virtual(52) fn Close();
            inst fn EndRead();
            virtual(40) fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_2(i: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(69) fn IsStartElement_0() -> bool = "IsStartElement";
            virtual(70) fn IsStartElement_Il2CppString_Il2CppString1(localname: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool = "IsStartElement";
            virtual(56) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(43) fn MoveToAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_2(i: i32) = "MoveToAttribute";
            virtual(65) fn MoveToContent() -> crate::System::Xml::XmlNodeType;
            virtual(48) fn MoveToElement() -> bool;
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            ctor fn New();
            virtual(50) fn Read() -> bool;
            virtual(49) fn ReadAttributeValue() -> bool;
            virtual(30) fn ReadContentAs(returnType: __il::Gc<crate::System::Type>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(60) fn ReadContentAsBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(61) fn ReadContentAsBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(22) fn ReadContentAsBoolean() -> bool;
            virtual(23) fn ReadContentAsDateTime() -> crate::System::DateTime;
            virtual(24) fn ReadContentAsDouble() -> f64;
            virtual(27) fn ReadContentAsInt() -> i32;
            virtual(28) fn ReadContentAsLong() -> i64;
            virtual(21) fn ReadContentAsObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(29) fn ReadContentAsString() -> __il::Gc<__il::Il2CppString>;
            virtual(64) fn ReadString() -> __il::Gc<__il::Il2CppString>;
            virtual(63) fn ReadValueChunk(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32;
            virtual(58) fn ResolveEntity();
            inst fn System_Xml_IXmlLineInfo_HasLineInfo() -> bool = "System.Xml.IXmlLineInfo.HasLineInfo";
            inst fn System_Xml_IXmlLineInfo_get_LineNumber() -> i32 = "System.Xml.IXmlLineInfo.get_LineNumber";
            inst fn System_Xml_IXmlLineInfo_get_LinePosition() -> i32 = "System.Xml.IXmlLineInfo.get_LinePosition";
            inst fn System_Xml_Serialization_IXmlTextParser_get_Normalized() -> bool = "System.Xml.Serialization.IXmlTextParser.get_Normalized";
            inst fn System_Xml_Serialization_IXmlTextParser_get_WhitespaceHandling() -> crate::System::Xml::WhitespaceHandling = "System.Xml.Serialization.IXmlTextParser.get_WhitespaceHandling";
            inst fn System_Xml_Serialization_IXmlTextParser_set_Normalized(value: bool) = "System.Xml.Serialization.IXmlTextParser.set_Normalized";
            inst fn System_Xml_Serialization_IXmlTextParser_set_WhitespaceHandling(value: crate::System::Xml::WhitespaceHandling) = "System.Xml.Serialization.IXmlTextParser.set_WhitespaceHandling";
            inst fn _ctor() = ".ctor";
            virtual(39) fn get_AttributeCount() -> i32;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(59) fn get_CanReadBinaryContent() -> bool;
            virtual(62) fn get_CanReadValueChunk() -> bool;
            virtual(57) fn get_CanResolveEntity() -> bool;
            virtual(12) fn get_Depth() -> i32;
            virtual(51) fn get_EOF() -> bool;
            virtual(72) fn get_HasAttributes() -> bool;
            inst fn get_InnerReader() -> __il::Gc<crate::System::Xml::XmlReader>;
            virtual(15) fn get_IsDefault() -> bool;
            virtual(14) fn get_IsEmptyElement() -> bool;
            virtual(8) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(55) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(9) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(10) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn get_QuoteChar() -> __il::Il2CppChar;
            virtual(53) fn get_ReadState() -> crate::System::Xml::ReadState;
            virtual(19) fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>;
            virtual(5) fn get_Settings() -> __il::Gc<crate::System::Xml::XmlReaderSettings>;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
