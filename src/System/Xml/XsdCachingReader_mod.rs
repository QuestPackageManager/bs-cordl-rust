use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XsdCachingReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XsdCachingReader", feature = "System+Xml+XsdCachingReader")]
    class XsdCachingReader: crate::System::Xml::XmlReader {
        implements {
            crate::System::Xml::IXmlLineInfo,
        }
        fields {
            pub coreReader: __il::Gc<crate::System::Xml::XmlReader>,
            pub coreReaderNameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub contentEvents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::ValidatingReaderNodeData>>>,
            pub attributeEvents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::ValidatingReaderNodeData>>>,
            pub cachedNode: __il::Gc<crate::System::Xml::ValidatingReaderNodeData>,
            pub cacheState: crate::System::Xml::XsdCachingReader_CachingReaderState,
            pub contentIndex: i32,
            pub attributeCount: i32,
            pub returnOriginalStringValues: bool,
            pub cacheHandler: __il::Gc<crate::System::Xml::CachingEventHandler>,
            pub currentAttrIndex: i32,
            pub currentContentIndex: i32,
            pub readAhead: bool,
            pub lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>,
            pub textNode: __il::Gc<crate::System::Xml::ValidatingReaderNodeData>,
        }
        types {
            #[cfg(feature = "System+Xml+XsdCachingReader+CachingReaderState")]
            pub CachingReaderState = crate::System::Xml::XsdCachingReader_CachingReaderState;
        }
        methods {
            inst fn AddAttribute(attIndex: i32) -> __il::Gc<crate::System::Xml::ValidatingReaderNodeData>;
            inst fn AddContent(nodeType: crate::System::Xml::XmlNodeType) -> __il::Gc<crate::System::Xml::ValidatingReaderNodeData>;
            inst fn ClearAttributesInfo();
            virtual(52) fn Close();
            inst fn CreateDummyTextNode(attributeValue: __il::Gc<__il::Il2CppString>, depth: i32) -> __il::Gc<crate::System::Xml::ValidatingReaderNodeData>;
            inst fn GetAttributeIndexWithPrefix(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetAttributeIndexWithoutPrefix(name: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(40) fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_2(i: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetCoreReader() -> __il::Gc<crate::System::Xml::XmlReader>;
            inst fn GetLineInfo() -> __il::Gc<crate::System::Xml::IXmlLineInfo>;
            inst fn Init();
            virtual(56) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(43) fn MoveToAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_2(i: i32) = "MoveToAttribute";
            virtual(48) fn MoveToElement() -> bool;
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlReader>, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>, handlerMethod: __il::Gc<crate::System::Xml::CachingEventHandler>);
            virtual(50) fn Read() -> bool;
            virtual(49) fn ReadAttributeValue() -> bool;
            inst fn ReadOriginalContentAsString() -> __il::Gc<__il::Il2CppString>;
            inst fn RecordAttributes();
            inst fn RecordEndElementNode();
            inst fn RecordTextNode(textValue: __il::Gc<__il::Il2CppString>, originalStringValue: __il::Gc<__il::Il2CppString>, depth: i32, lineNo: i32, linePos: i32) -> __il::Gc<crate::System::Xml::ValidatingReaderNodeData>;
            inst fn Reset(reader: __il::Gc<crate::System::Xml::XmlReader>);
            virtual(58) fn ResolveEntity();
            inst fn SetToReplayMode();
            virtual(54) fn Skip();
            inst fn SwitchTextNodeAndEndElement(textValue: __il::Gc<__il::Il2CppString>, originalStringValue: __il::Gc<__il::Il2CppString>);
            inst fn System_Xml_IXmlLineInfo_HasLineInfo() -> bool = "System.Xml.IXmlLineInfo.HasLineInfo";
            inst fn System_Xml_IXmlLineInfo_get_LineNumber() -> i32 = "System.Xml.IXmlLineInfo.get_LineNumber";
            inst fn System_Xml_IXmlLineInfo_get_LinePosition() -> i32 = "System.Xml.IXmlLineInfo.get_LinePosition";
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlReader>, lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>, handlerMethod: __il::Gc<crate::System::Xml::CachingEventHandler>) = ".ctor";
            virtual(39) fn get_AttributeCount() -> i32;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_Depth() -> i32;
            virtual(51) fn get_EOF() -> bool;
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
            virtual(5) fn get_Settings() -> __il::Gc<crate::System::Xml::XmlReaderSettings>;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XsdCachingReader+CachingReaderState")]
cordl_type! {
    #[il2cpp("System.Xml", "XsdCachingReader/CachingReaderState")]
    enum XsdCachingReader_CachingReaderState: i32 {
        Error = 5i32,
        Init = 1i32,
        None = 0i32,
        ReaderClosed = 4i32,
        Record = 2i32,
        Replay = 3i32,
    }
}
