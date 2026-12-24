use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlReader", feature = "System+Xml+XmlReader")]
    class XmlReader: __il::Il2CppObject, contract = XmlReader_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            static fn AddLineInfo(message: __il::Gc<__il::Il2CppString>, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>) -> __il::Gc<__il::Il2CppString>;
            static fn CalcBufferSize(input: __il::Gc<crate::System::IO::Stream>) -> i32;
            inst fn CanReadContentAs_1() -> bool = "CanReadContentAs";
            static fn CanReadContentAs_XmlNodeType0(nodeType: crate::System::Xml::XmlNodeType) -> bool = "CanReadContentAs";
            virtual(52) fn Close();
            inst fn CreateReadContentAsException_Il2CppString0(methodName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception> = "CreateReadContentAsException";
            static fn CreateReadContentAsException_XmlNodeType_IXmlLineInfo1(methodName: __il::Gc<__il::Il2CppString>, nodeType: crate::System::Xml::XmlNodeType, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>) -> __il::Gc<crate::System::Exception> = "CreateReadContentAsException";
            inst fn CreateReadElementContentAsException_Il2CppString0(methodName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception> = "CreateReadElementContentAsException";
            static fn CreateReadElementContentAsException_XmlNodeType_IXmlLineInfo1(methodName: __il::Gc<__il::Il2CppString>, nodeType: crate::System::Xml::XmlNodeType, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>) -> __il::Gc<crate::System::Exception> = "CreateReadElementContentAsException";
            static fn CreateSqlReader(input: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>, inputContext: __il::Gc<crate::System::Xml::XmlParserContext>) -> __il::Gc<crate::System::Xml::XmlReader>;
            inst fn CreateWriterForInnerOuterXml(sw: __il::Gc<crate::System::IO::StringWriter>) -> __il::Gc<crate::System::Xml::XmlWriter>;
            static fn Create_Stream0(input: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>, baseUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlReader> = "Create";
            static fn Create_TextReader1(input: __il::Gc<crate::System::IO::TextReader>, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>, baseUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlReader> = "Create";
            inst fn Dispose_0() = "Dispose";
            virtual(73) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn FinishReadElementContentAsXxx();
            abstract(40) fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            abstract(41) fn GetAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            abstract(42) fn GetAttribute_i32_2(i: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            static fn HasValueInternal(nodeType: crate::System::Xml::XmlNodeType) -> bool;
            inst fn InternalReadContentAsString() -> __il::Gc<__il::Il2CppString>;
            virtual(69) fn IsStartElement_0() -> bool = "IsStartElement";
            virtual(70) fn IsStartElement_Il2CppString_Il2CppString1(localname: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool = "IsStartElement";
            static fn IsTextualNode(nodeType: crate::System::Xml::XmlNodeType) -> bool;
            abstract(56) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            abstract(43) fn MoveToAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            abstract(44) fn MoveToAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_2(i: i32) = "MoveToAttribute";
            virtual(65) fn MoveToContent() -> crate::System::Xml::XmlNodeType;
            abstract(48) fn MoveToElement() -> bool;
            abstract(46) fn MoveToFirstAttribute() -> bool;
            abstract(47) fn MoveToNextAttribute() -> bool;
            ctor fn New();
            abstract(50) fn Read() -> bool;
            abstract(49) fn ReadAttributeValue() -> bool;
            virtual(30) fn ReadContentAs(returnType: __il::Gc<crate::System::Type>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(60) fn ReadContentAsBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(61) fn ReadContentAsBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(22) fn ReadContentAsBoolean() -> bool;
            virtual(23) fn ReadContentAsDateTime() -> crate::System::DateTime;
            virtual(26) fn ReadContentAsDecimal() -> crate::System::Decimal;
            virtual(24) fn ReadContentAsDouble() -> f64;
            virtual(25) fn ReadContentAsFloat() -> f32;
            virtual(27) fn ReadContentAsInt() -> i32;
            virtual(28) fn ReadContentAsLong() -> i64;
            virtual(21) fn ReadContentAsObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(29) fn ReadContentAsString() -> __il::Gc<__il::Il2CppString>;
            virtual(31) fn ReadElementContentAsBoolean() -> bool;
            virtual(32) fn ReadElementContentAsDateTime() -> crate::System::DateTime;
            virtual(35) fn ReadElementContentAsDecimal() -> crate::System::Decimal;
            virtual(33) fn ReadElementContentAsDouble() -> f64;
            virtual(34) fn ReadElementContentAsFloat() -> f32;
            virtual(36) fn ReadElementContentAsInt() -> i32;
            virtual(37) fn ReadElementContentAsLong() -> i64;
            virtual(38) fn ReadElementContentAsString() -> __il::Gc<__il::Il2CppString>;
            virtual(67) fn ReadElementString() -> __il::Gc<__il::Il2CppString>;
            virtual(68) fn ReadEndElement();
            virtual(71) fn ReadInnerXml() -> __il::Gc<__il::Il2CppString>;
            virtual(66) fn ReadStartElement();
            virtual(64) fn ReadString() -> __il::Gc<__il::Il2CppString>;
            virtual(63) fn ReadValueChunk(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32;
            abstract(58) fn ResolveEntity();
            inst fn SetNamespacesFlag(xtw: __il::Gc<crate::System::Xml::XmlTextWriter>);
            inst fn SetupReadElementContentAsXxx(methodName: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(54) fn Skip();
            inst fn SkipSubtree() -> bool;
            inst fn WriteAttributeValue(xtw: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn WriteNode(xtw: __il::Gc<crate::System::Xml::XmlWriter>, defattr: bool);
            inst fn _ctor() = ".ctor";
            abstract(39) fn get_AttributeCount() -> i32;
            abstract(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(59) fn get_CanReadBinaryContent() -> bool;
            virtual(62) fn get_CanReadValueChunk() -> bool;
            virtual(57) fn get_CanResolveEntity() -> bool;
            abstract(12) fn get_Depth() -> i32;
            virtual(75) fn get_DtdInfo() -> __il::Gc<crate::System::Xml::IDtdInfo>;
            abstract(51) fn get_EOF() -> bool;
            virtual(72) fn get_HasAttributes() -> bool;
            virtual(15) fn get_IsDefault() -> bool;
            inst fn get_IsDefaultInternal() -> bool;
            abstract(14) fn get_IsEmptyElement() -> bool;
            abstract(8) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            abstract(55) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(74) fn get_NamespaceManager() -> __il::Gc<crate::System::Xml::XmlNamespaceManager>;
            abstract(9) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            abstract(6) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            abstract(10) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn get_QuoteChar() -> __il::Il2CppChar;
            abstract(53) fn get_ReadState() -> crate::System::Xml::ReadState;
            virtual(19) fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>;
            virtual(5) fn get_Settings() -> __il::Gc<crate::System::Xml::XmlReaderSettings>;
            abstract(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
