use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XsdValidatingReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XsdValidatingReader", feature = "System+Xml+XsdValidatingReader")]
    class XsdValidatingReader: crate::System::Xml::XmlReader {
        implements {
            crate::System::Xml::IXmlLineInfo,
            crate::System::Xml::IXmlNamespaceResolver,
            crate::System::Xml::Schema::IXmlSchemaInfo,
        }
        fields {
            pub coreReader: __il::Gc<crate::System::Xml::XmlReader>,
            pub coreReaderNSResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>,
            pub thisNSResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>,
            pub validator: __il::Gc<crate::System::Xml::Schema::XmlSchemaValidator>,
            pub xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>,
            pub validationEvent: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>,
            pub validationState: crate::System::Xml::XsdValidatingReader_ValidatingReaderState,
            pub valueGetter: __il::Gc<crate::System::Xml::Schema::XmlValueGetter>,
            pub nsManager: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
            pub manageNamespaces: bool,
            pub processInlineSchema: bool,
            pub replayCache: bool,
            pub cachedNode: __il::Gc<crate::System::Xml::ValidatingReaderNodeData>,
            pub attributePSVI: __il::Gc<crate::System::Xml::AttributePSVIInfo>,
            pub attributeCount: i32,
            pub coreReaderAttributeCount: i32,
            pub currentAttrIndex: i32,
            pub attributePSVINodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::AttributePSVIInfo>>>,
            pub defaultAttributes: __il::Gc<crate::System::Collections::ArrayList>,
            pub inlineSchemaParser: __il::Gc<crate::System::Xml::Schema::Parser>,
            pub atomicValue: __il::Gc<__il::Il2CppObject>,
            pub xmlSchemaInfo: __il::Gc<crate::System::Xml::Schema::XmlSchemaInfo>,
            pub originalAtomicValueString: __il::Gc<__il::Il2CppString>,
            pub coreReaderNameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub cachingReader: __il::Gc<crate::System::Xml::XsdCachingReader>,
            pub textNode: __il::Gc<crate::System::Xml::ValidatingReaderNodeData>,
            pub NsXmlNs: __il::Gc<__il::Il2CppString>,
            pub NsXs: __il::Gc<__il::Il2CppString>,
            pub NsXsi: __il::Gc<__il::Il2CppString>,
            pub XsiType: __il::Gc<__il::Il2CppString>,
            pub XsiNil: __il::Gc<__il::Il2CppString>,
            pub XsdSchema: __il::Gc<__il::Il2CppString>,
            pub XsiSchemaLocation: __il::Gc<__il::Il2CppString>,
            pub XsiNoNamespaceSchemaLocation: __il::Gc<__il::Il2CppString>,
            pub xmlCharType: crate::System::Xml::XmlCharType,
            pub lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>,
            pub readBinaryHelper: __il::Gc<crate::System::Xml::ReadContentAsBinaryHelper>,
            pub savedState: crate::System::Xml::XsdValidatingReader_ValidatingReaderState,
        }
        types {
            #[cfg(feature = "System+Xml+XsdValidatingReader+ValidatingReaderState")]
            pub ValidatingReaderState = crate::System::Xml::XsdValidatingReader_ValidatingReaderState;
        }
        methods {
            inst fn AddAttributePSVI(attIndex: i32) -> __il::Gc<crate::System::Xml::AttributePSVIInfo>;
            inst fn CachingCallBack(cachingReader: __il::Gc<crate::System::Xml::XsdCachingReader>);
            inst fn ClearAttributesInfo();
            virtual(52) fn Close();
            inst fn CreateDummyTextNode(attributeValue: __il::Gc<__il::Il2CppString>, depth: i32) -> __il::Gc<crate::System::Xml::ValidatingReaderNodeData>;
            inst fn GetAttributePSVI_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::AttributePSVIInfo> = "GetAttributePSVI";
            inst fn GetAttributePSVI_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::AttributePSVIInfo> = "GetAttributePSVI";
            virtual(40) fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_2(i: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetCachingReader() -> __il::Gc<crate::System::Xml::XsdCachingReader>;
            inst fn GetDefaultAttribute_Il2CppString__cordl_bool1(attrLocalName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, updatePosition: bool) -> __il::Gc<crate::System::Xml::ValidatingReaderNodeData> = "GetDefaultAttribute";
            inst fn GetDefaultAttribute__cordl_bool0(name: __il::Gc<__il::Il2CppString>, updatePosition: bool) -> __il::Gc<crate::System::Xml::ValidatingReaderNodeData> = "GetDefaultAttribute";
            inst fn GetIsDefault();
            inst fn GetMemberType();
            inst fn GetOriginalAtomicValueStringOfElement() -> __il::Gc<__il::Il2CppString>;
            inst fn GetStringValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn HasLineInfo() -> bool;
            inst fn Init();
            inst fn InternalReadContentAsObject_0() -> __il::Gc<__il::Il2CppObject> = "InternalReadContentAsObject";
            inst fn InternalReadContentAsObject__cordl_bool1(unwrapTypedValue: bool) -> __il::Gc<__il::Il2CppObject> = "InternalReadContentAsObject";
            inst fn InternalReadContentAsObject__cordl_bool_ByRefMut2(unwrapTypedValue: bool, originalStringValue: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppObject> = "InternalReadContentAsObject";
            inst fn InternalReadElementContentAsObject_ByRefMut0(xmlType: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchemaType>>) -> __il::Gc<__il::Il2CppObject> = "InternalReadElementContentAsObject";
            inst fn InternalReadElementContentAsObject__cordl_bool1(xmlType: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchemaType>>, unwrapTypedValue: bool) -> __il::Gc<__il::Il2CppObject> = "InternalReadElementContentAsObject";
            inst fn InternalReadElementContentAsObject__cordl_bool_ByRefMut2(xmlType: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchemaType>>, unwrapTypedValue: bool, originalString: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppObject> = "InternalReadElementContentAsObject";
            inst fn IsXSDRoot(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(56) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(43) fn MoveToAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_2(i: i32) = "MoveToAttribute";
            virtual(48) fn MoveToElement() -> bool;
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            ctor fn New_XmlReader_XmlResolver_XmlReaderSettings1(reader: __il::Gc<crate::System::Xml::XmlReader>, xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>, readerSettings: __il::Gc<crate::System::Xml::XmlReaderSettings>);
            ctor fn New_XmlSchemaObject0(reader: __il::Gc<crate::System::Xml::XmlReader>, xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>, readerSettings: __il::Gc<crate::System::Xml::XmlReaderSettings>, partialValidationType: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn ProcessElementEvent();
            inst fn ProcessEndElementEvent();
            inst fn ProcessInlineSchema();
            inst fn ProcessReaderEvent();
            virtual(50) fn Read() -> bool;
            inst fn ReadAheadForMemberType();
            virtual(49) fn ReadAttributeValue() -> bool;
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
            inst fn ReadTillEndElement() -> __il::Gc<__il::Il2CppObject>;
            virtual(58) fn ResolveEntity();
            inst fn ReturnBoxedValue(typedValue: __il::Gc<__il::Il2CppObject>, xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, unWrap: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn SetupValidator(readerSettings: __il::Gc<crate::System::Xml::XmlReaderSettings>, reader: __il::Gc<crate::System::Xml::XmlReader>, partialValidationType: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            virtual(54) fn Skip();
            inst fn SwitchReader();
            inst fn System_Xml_IXmlNamespaceResolver_GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>> = "System.Xml.IXmlNamespaceResolver.GetNamespacesInScope";
            inst fn System_Xml_IXmlNamespaceResolver_LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupNamespace";
            inst fn System_Xml_IXmlNamespaceResolver_LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupPrefix";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_IsDefault() -> bool = "System.Xml.Schema.IXmlSchemaInfo.get_IsDefault";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_IsNil() -> bool = "System.Xml.Schema.IXmlSchemaInfo.get_IsNil";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_MemberType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType> = "System.Xml.Schema.IXmlSchemaInfo.get_MemberType";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_SchemaAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute> = "System.Xml.Schema.IXmlSchemaInfo.get_SchemaAttribute";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_SchemaElement() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement> = "System.Xml.Schema.IXmlSchemaInfo.get_SchemaElement";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_SchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType> = "System.Xml.Schema.IXmlSchemaInfo.get_SchemaType";
            inst fn System_Xml_Schema_IXmlSchemaInfo_get_Validity() -> crate::System::Xml::Schema::XmlSchemaValidity = "System.Xml.Schema.IXmlSchemaInfo.get_Validity";
            inst fn ValidateAttributes();
            inst fn _ctor_XmlReader_XmlResolver_XmlReaderSettings1(reader: __il::Gc<crate::System::Xml::XmlReader>, xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>, readerSettings: __il::Gc<crate::System::Xml::XmlReaderSettings>) = ".ctor";
            inst fn _ctor_XmlSchemaObject0(reader: __il::Gc<crate::System::Xml::XmlReader>, xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>, readerSettings: __il::Gc<crate::System::Xml::XmlReaderSettings>, partialValidationType: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = ".ctor";
            virtual(39) fn get_AttributeCount() -> i32;
            inst fn get_AttributeSchemaInfo() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaInfo>;
            inst fn get_AttributeXmlType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(59) fn get_CanReadBinaryContent() -> bool;
            virtual(12) fn get_Depth() -> i32;
            virtual(51) fn get_EOF() -> bool;
            inst fn get_ElementXmlType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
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
            virtual(19) fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>;
            virtual(5) fn get_Settings() -> __il::Gc<crate::System::Xml::XmlReaderSettings>;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XsdValidatingReader+ValidatingReaderState")]
cordl_type! {
    #[il2cpp("System.Xml", "XsdValidatingReader/ValidatingReaderState")]
    enum XsdValidatingReader_ValidatingReaderState: i32 {
        None = 0i32,
        Init = 1i32,
        Read = 2i32,
        OnAttribute = 3i32,
        ClearAttributes = 4i32,
        ParseInlineSchema = 5i32,
        ReadAhead = 6i32,
        OnReadBinaryContent = 7i32,
        ReaderClosed = 8i32,
        _cordl_EOF = 9i32 => "EOF",
        Error = 10i32,
        OnReadAttributeValue = -2i32,
        OnDefaultAttribute = -1i32,
    }
}
