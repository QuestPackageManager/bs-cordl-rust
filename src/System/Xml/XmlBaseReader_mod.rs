use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader", feature = "System+Xml+XmlBaseReader")]
    class XmlBaseReader: crate::System::Xml::XmlDictionaryReader, contract = XmlBaseReader_Methods {
        fields {
            pub bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>,
            pub node: __il::Gc<crate::System::Xml::XmlBaseReader_XmlNode>,
            pub nsMgr: __il::Gc<crate::System::Xml::XmlBaseReader_NamespaceManager>,
            pub elementNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseReader_XmlElementNode>>>,
            pub attributeNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode>>>,
            pub atomicTextNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlAtomicTextNode>,
            pub depth: i32,
            pub attributeCount: i32,
            pub attributeStart: i32,
            pub quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub declarationNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlDeclarationNode>,
            pub complexTextNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlComplexTextNode>,
            pub whitespaceTextNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlWhitespaceTextNode>,
            pub cdataNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlCDataNode>,
            pub commentNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlCommentNode>,
            pub rootElementNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlElementNode>,
            pub attributeIndex: i32,
            pub chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub localName: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub value: __il::Gc<__il::Il2CppString>,
            pub trailCharCount: i32,
            pub trailByteCount: i32,
            pub trailChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub trailBytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub rootElement: bool,
            pub readingElement: bool,
            pub signingWriter: __il::Gc<crate::System::Xml::XmlSigningNodeWriter>,
            pub signing: bool,
            pub attributeSorter: __il::Gc<crate::System::Xml::XmlBaseReader_AttributeSorter>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlBaseReader+AttributeSorter")]
            pub AttributeSorter = crate::System::Xml::XmlBaseReader_AttributeSorter;
            #[cfg(feature = "System+Xml+XmlBaseReader+Namespace")]
            pub Namespace = crate::System::Xml::XmlBaseReader_Namespace;
            #[cfg(feature = "System+Xml+XmlBaseReader+NamespaceManager")]
            pub NamespaceManager = crate::System::Xml::XmlBaseReader_NamespaceManager;
            #[cfg(feature = "System+Xml+XmlBaseReader+QNameType")]
            pub QNameType = crate::System::Xml::XmlBaseReader_QNameType;
            #[cfg(feature = "System+Xml+XmlBaseReader+QuotaNameTable")]
            pub QuotaNameTable = crate::System::Xml::XmlBaseReader_QuotaNameTable;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlAtomicTextNode")]
            pub XmlAtomicTextNode = crate::System::Xml::XmlBaseReader_XmlAtomicTextNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlAttributeNode")]
            pub XmlAttributeNode = crate::System::Xml::XmlBaseReader_XmlAttributeNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlAttributeTextNode")]
            pub XmlAttributeTextNode = crate::System::Xml::XmlBaseReader_XmlAttributeTextNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlCDataNode")]
            pub XmlCDataNode = crate::System::Xml::XmlBaseReader_XmlCDataNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlClosedNode")]
            pub XmlClosedNode = crate::System::Xml::XmlBaseReader_XmlClosedNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlCommentNode")]
            pub XmlCommentNode = crate::System::Xml::XmlBaseReader_XmlCommentNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlComplexTextNode")]
            pub XmlComplexTextNode = crate::System::Xml::XmlBaseReader_XmlComplexTextNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlDeclarationNode")]
            pub XmlDeclarationNode = crate::System::Xml::XmlBaseReader_XmlDeclarationNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlElementNode")]
            pub XmlElementNode = crate::System::Xml::XmlBaseReader_XmlElementNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlEndElementNode")]
            pub XmlEndElementNode = crate::System::Xml::XmlBaseReader_XmlEndElementNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlEndOfFileNode")]
            pub XmlEndOfFileNode = crate::System::Xml::XmlBaseReader_XmlEndOfFileNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlInitialNode")]
            pub XmlInitialNode = crate::System::Xml::XmlBaseReader_XmlInitialNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlNode")]
            pub XmlNode = crate::System::Xml::XmlBaseReader_XmlNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlTextNode")]
            pub XmlTextNode = crate::System::Xml::XmlBaseReader_XmlTextNode;
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlWhitespaceTextNode")]
            pub XmlWhitespaceTextNode = crate::System::Xml::XmlBaseReader_XmlWhitespaceTextNode;
        }
        methods {
            inst fn AddAttribute_1() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode> = "AddAttribute";
            inst fn AddAttribute_XmlBaseReader_QNameType__cordl_bool0(qnameType: crate::System::Xml::XmlBaseReader_QNameType, isAtomicValue: bool) -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode> = "AddAttribute";
            inst fn AddNamespace() -> __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>;
            inst fn AddXmlAttribute() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode>;
            inst fn AddXmlnsAttribute(ns: __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>) -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode>;
            inst fn CheckAttributes(attributeNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode>>>, attributeCount: i32);
            inst fn CheckDeclAttribute(index: i32, localName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, checkLower: bool, valueSR: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CheckStandalone(attr: i32) -> bool;
            virtual(52) fn Close();
            inst fn EnterScope() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlElementNode>;
            inst fn ExitScope();
            inst fn FixXmlAttribute(attributeNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode>);
            inst fn GetAttributeNode_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode> = "GetAttributeNode";
            inst fn GetAttributeNode_Il2CppString_Il2CppString2(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode> = "GetAttributeNode";
            inst fn GetAttributeNode_i32_0(index: i32) -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode> = "GetAttributeNode";
            virtual(40) fn GetAttribute_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString2(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_0(index: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetCharBuffer(count: i32) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            inst fn GetLocalName(enforceAtomization: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn GetNamespaceUri(enforceAtomization: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn GetOpenElements() -> __il::Gc<__il::Il2CppString>;
            virtual(83) fn IndexOfLocalName(localNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> i32;
            virtual(78) fn IsLocalName_Il2CppString0(localName: __il::Gc<__il::Il2CppString>) -> bool = "IsLocalName";
            virtual(79) fn IsLocalName_XmlDictionaryString1(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "IsLocalName";
            virtual(80) fn IsNamespaceUri_Il2CppString0(namespaceUri: __il::Gc<__il::Il2CppString>) -> bool = "IsNamespaceUri";
            virtual(81) fn IsNamespaceUri_XmlDictionaryString1(namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "IsNamespaceUri";
            inst fn IsStartElement_0() -> bool = "IsStartElement";
            virtual(70) fn IsStartElement_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> bool = "IsStartElement";
            virtual(82) fn IsStartElement_XmlDictionaryString_XmlDictionaryString2(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "IsStartElement";
            virtual(56) fn LookupNamespace_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "LookupNamespace";
            inst fn LookupNamespace_PrefixHandle2(prefix: __il::Gc<crate::System::Xml::PrefixHandle>) -> __il::Gc<crate::System::Xml::XmlBaseReader_Namespace> = "LookupNamespace";
            inst fn LookupNamespace_PrefixHandleType1(prefix: crate::System::Xml::PrefixHandleType) -> __il::Gc<crate::System::Xml::XmlBaseReader_Namespace> = "LookupNamespace";
            inst fn MoveToAtomicText() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlAtomicTextNode>;
            virtual(43) fn MoveToAttribute_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString_Il2CppString2(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_0(index: i32) = "MoveToAttribute";
            inst fn MoveToCData() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlCDataNode>;
            inst fn MoveToComment() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlCommentNode>;
            inst fn MoveToComplexText() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlComplexTextNode>;
            virtual(65) fn MoveToContent() -> crate::System::Xml::XmlNodeType;
            inst fn MoveToDeclaration() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlDeclarationNode>;
            virtual(48) fn MoveToElement() -> bool;
            inst fn MoveToEndElement();
            inst fn MoveToEndOfFile();
            virtual(46) fn MoveToFirstAttribute() -> bool;
            inst fn MoveToInitial(quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>);
            virtual(47) fn MoveToNextAttribute() -> bool;
            inst fn MoveToNode(node: __il::Gc<crate::System::Xml::XmlBaseReader_XmlNode>);
            inst fn MoveToWhitespaceText() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlTextNode>;
            ctor fn New();
            inst fn ProcessAttributes_0() = "ProcessAttributes";
            inst fn ProcessAttributes_Il2CppArray_i32_1(attributeNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode>>>, attributeCount: i32) = "ProcessAttributes";
            virtual(49) fn ReadAttributeValue() -> bool;
            inst fn ReadBytes(encoding: __il::Gc<crate::System::Text::Encoding>, byteBlock: i32, charBlock: i32, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, byteCount: i32, readContent: bool) -> i32;
            virtual(30) fn ReadContentAs(_cordl_type: __il::Gc<crate::System::Type>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(86) fn ReadContentAsBase64_0() -> __il::Gc<__il::Il2CppArray<u8>> = "ReadContentAsBase64";
            virtual(60) fn ReadContentAsBase64_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32 = "ReadContentAsBase64";
            virtual(61) fn ReadContentAsBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(22) fn ReadContentAsBoolean() -> bool;
            virtual(23) fn ReadContentAsDateTime() -> crate::System::DateTime;
            virtual(26) fn ReadContentAsDecimal() -> crate::System::Decimal;
            virtual(24) fn ReadContentAsDouble() -> f64;
            virtual(25) fn ReadContentAsFloat() -> f32;
            virtual(89) fn ReadContentAsGuid() -> crate::System::Guid;
            virtual(27) fn ReadContentAsInt() -> i32;
            virtual(28) fn ReadContentAsLong() -> i64;
            virtual(21) fn ReadContentAsObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(29) fn ReadContentAsString() -> __il::Gc<__il::Il2CppString>;
            virtual(90) fn ReadContentAsTimeSpan() -> crate::System::TimeSpan;
            virtual(88) fn ReadContentAsUniqueId() -> __il::Gc<crate::System::Xml::UniqueId>;
            virtual(38) fn ReadElementContentAsString() -> __il::Gc<__il::Il2CppString>;
            virtual(67) fn ReadElementString() -> __il::Gc<__il::Il2CppString>;
            virtual(68) fn ReadEndElement();
            virtual(66) fn ReadStartElement();
            virtual(85) fn ReadValueAsBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(63) fn ReadValueChunk(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) -> i32;
            virtual(58) fn ResolveEntity();
            inst fn SignAttribute(writer: __il::Gc<crate::System::Xml::XmlSigningNodeWriter>, attributeNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode>);
            inst fn SignEndElement(writer: __il::Gc<crate::System::Xml::XmlSigningNodeWriter>);
            inst fn SignNode_1() = "SignNode";
            inst fn SignNode_XmlSigningNodeWriter0(writer: __il::Gc<crate::System::Xml::XmlSigningNodeWriter>) = "SignNode";
            inst fn SignStartElement(writer: __il::Gc<crate::System::Xml::XmlSigningNodeWriter>);
            virtual(54) fn Skip();
            inst fn SkipValue(node: __il::Gc<crate::System::Xml::XmlBaseReader_XmlNode>);
            virtual(84) fn TryGetBase64ContentLength(length: __il::ByRefMut<i32>) -> bool;
            virtual(94) fn TryGetLocalNameAsDictionaryString(localName: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            virtual(95) fn TryGetNamespaceUriAsDictionaryString(localName: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            virtual(96) fn TryGetValueAsDictionaryString(value: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(39) fn get_AttributeCount() -> i32;
            static fn get_Base64Encoding() -> __il::Gc<crate::System::Text::Base64Encoding>;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            static fn get_BinHexEncoding() -> __il::Gc<crate::System::Text::BinHexEncoding>;
            inst fn get_BufferReader() -> __il::Gc<crate::System::Xml::XmlBufferReader>;
            virtual(59) fn get_CanReadBinaryContent() -> bool;
            virtual(62) fn get_CanReadValueChunk() -> bool;
            inst fn get_Depth() -> i32;
            virtual(51) fn get_EOF() -> bool;
            inst fn get_ElementNode() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlElementNode>;
            virtual(15) fn get_IsDefault() -> bool;
            inst fn get_IsEmptyElement() -> bool;
            virtual(8) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(55) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(9) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Node() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlNode>;
            inst fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_OutsideRootElement() -> bool;
            virtual(10) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(76) fn get_Quotas() -> __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>;
            virtual(16) fn get_QuoteChar() -> __il::Il2CppChar;
            virtual(53) fn get_ReadState() -> crate::System::Xml::ReadState;
            inst fn get_Signing() -> bool;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+AttributeSorter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/AttributeSorter", feature = "System+Xml+XmlBaseReader+AttributeSorter")]
    class XmlBaseReader_AttributeSorter: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
        }
        fields {
            pub indeces: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub attributeNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode>>>,
            pub attributeCount: i32,
            pub attributeIndex1: i32,
            pub attributeIndex2: i32,
        }
        methods {
            inst fn Close();
            inst fn Compare(obj1: __il::Gc<__il::Il2CppObject>, obj2: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn CompareQNameType(type1: crate::System::Xml::XmlBaseReader_QNameType, type2: crate::System::Xml::XmlBaseReader_QNameType) -> i32;
            inst fn GetIndeces(attributeIndex1: __il::ByRefMut<i32>, attributeIndex2: __il::ByRefMut<i32>);
            inst fn IsSorted() -> bool;
            ctor fn New();
            inst fn Sort_1() -> bool = "Sort";
            inst fn Sort_Il2CppArray_i32_0(attributeNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeNode>>>, attributeCount: i32) -> bool = "Sort";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+Namespace")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/Namespace", feature = "System+Xml+XmlBaseReader+Namespace")]
    class XmlBaseReader_Namespace: __il::Il2CppObject {
        fields {
            pub prefix: __il::Gc<crate::System::Xml::PrefixHandle>,
            pub uri: __il::Gc<crate::System::Xml::StringHandle>,
            pub depth: i32,
            pub outerUri: __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>,
            pub uriString: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Clear();
            inst fn IsUri_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> bool = "IsUri";
            inst fn IsUri_XmlDictionaryString1(s: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "IsUri";
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
            inst fn get_Depth() -> i32;
            inst fn get_OuterUri() -> __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>;
            inst fn get_Prefix() -> __il::Gc<crate::System::Xml::PrefixHandle>;
            inst fn get_Uri() -> __il::Gc<crate::System::Xml::StringHandle>;
            inst fn set_Depth(value: i32);
            inst fn set_OuterUri(value: __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+NamespaceManager")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/NamespaceManager", feature = "System+Xml+XmlBaseReader+NamespaceManager")]
    class XmlBaseReader_NamespaceManager: __il::Il2CppObject {
        fields {
            pub bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>,
            pub namespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseReader_Namespace>>>,
            pub nsCount: i32,
            pub depth: i32,
            pub shortPrefixUri: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseReader_Namespace>>>,
            pub attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseReader_NamespaceManager_XmlAttribute>>>,
            pub attributeCount: i32,
            pub space: crate::System::Xml::XmlSpace,
            pub lang: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlBaseReader+NamespaceManager+XmlAttribute")]
            pub XmlAttribute = crate::System::Xml::XmlBaseReader_NamespaceManager_XmlAttribute;
        }
        methods {
            inst fn AddAttribute();
            inst fn AddLangAttribute(lang: __il::Gc<__il::Il2CppString>);
            inst fn AddNamespace() -> __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>;
            inst fn AddSpaceAttribute(space: crate::System::Xml::XmlSpace);
            inst fn Clear();
            inst fn Close();
            inst fn EnterScope();
            inst fn ExitScope();
            inst fn LookupNamespace_Il2CppString2(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlBaseReader_Namespace> = "LookupNamespace";
            inst fn LookupNamespace_PrefixHandle1(prefix: __il::Gc<crate::System::Xml::PrefixHandle>) -> __il::Gc<crate::System::Xml::XmlBaseReader_Namespace> = "LookupNamespace";
            inst fn LookupNamespace_PrefixHandleType0(prefix: crate::System::Xml::PrefixHandleType) -> __il::Gc<crate::System::Xml::XmlBaseReader_Namespace> = "LookupNamespace";
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn Register(nameSpace: __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>);
            inst fn TryGetShortPrefix(s: __il::Gc<__il::Il2CppString>, shortPrefix: __il::ByRefMut<crate::System::Xml::PrefixHandleType>) -> bool;
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
            static fn get_EmptyNamespace() -> __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>;
            inst fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            static fn get_XmlNamespace() -> __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>;
            inst fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+NamespaceManager+XmlAttribute")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/NamespaceManager/XmlAttribute", feature = "System+Xml+XmlBaseReader+NamespaceManager+XmlAttribute")]
    class XmlBaseReader_NamespaceManager_XmlAttribute: __il::Il2CppObject {
        fields {
            pub space: crate::System::Xml::XmlSpace,
            pub lang: __il::Gc<__il::Il2CppString>,
            pub depth: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Depth() -> i32;
            inst fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
            inst fn set_Depth(value: i32);
            inst fn set_XmlLang(value: __il::Gc<__il::Il2CppString>);
            inst fn set_XmlSpace(value: crate::System::Xml::XmlSpace);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+QNameType")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/QNameType")]
    enum XmlBaseReader_QNameType: i32 {
        Normal = 0i32,
        Xmlns = 1i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+QuotaNameTable")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/QuotaNameTable", feature = "System+Xml+XmlBaseReader+QuotaNameTable")]
    class XmlBaseReader_QuotaNameTable: crate::System::Xml::XmlNameTable {
        fields {
            pub reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub maxCharCount: i32,
            pub charCount: i32,
        }
        methods {
            virtual(6) fn Add_Il2CppArray_i32_i32_1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) -> __il::Gc<__il::Il2CppString> = "Add";
            virtual(7) fn Add_Il2CppString2(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Add";
            inst fn Add_i32_0(charCount: i32) = "Add";
            virtual(4) fn Get_Il2CppArray_i32_i32_0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) -> __il::Gc<__il::Il2CppString> = "Get";
            virtual(5) fn Get_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Get";
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, maxCharCount: i32);
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, maxCharCount: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlAtomicTextNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlAtomicTextNode", feature = "System+Xml+XmlBaseReader+XmlAtomicTextNode")]
    class XmlBaseReader_XmlAtomicTextNode: crate::System::Xml::XmlBaseReader_XmlTextNode {
        methods {
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlAttributeNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlAttributeNode", feature = "System+Xml+XmlBaseReader+XmlAttributeNode")]
    class XmlBaseReader_XmlAttributeNode: crate::System::Xml::XmlBaseReader_XmlNode {
        methods {
            ctor fn New_PrefixHandle_StringHandle_ValueHandle1(prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>);
            ctor fn New_XmlBufferReader0(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor_PrefixHandle_StringHandle_ValueHandle1(prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>) = ".ctor";
            inst fn _ctor_XmlBufferReader0(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlAttributeTextNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlAttributeTextNode", feature = "System+Xml+XmlBaseReader+XmlAttributeTextNode")]
    class XmlBaseReader_XmlAttributeTextNode: crate::System::Xml::XmlBaseReader_XmlTextNode {
        methods {
            ctor fn New(prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>);
            inst fn _ctor(prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlCDataNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlCDataNode", feature = "System+Xml+XmlBaseReader+XmlCDataNode")]
    class XmlBaseReader_XmlCDataNode: crate::System::Xml::XmlBaseReader_XmlTextNode {
        methods {
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlClosedNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlClosedNode", feature = "System+Xml+XmlBaseReader+XmlClosedNode")]
    class XmlBaseReader_XmlClosedNode: crate::System::Xml::XmlBaseReader_XmlNode {
        methods {
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlCommentNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlCommentNode", feature = "System+Xml+XmlBaseReader+XmlCommentNode")]
    class XmlBaseReader_XmlCommentNode: crate::System::Xml::XmlBaseReader_XmlNode {
        methods {
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlComplexTextNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlComplexTextNode", feature = "System+Xml+XmlBaseReader+XmlComplexTextNode")]
    class XmlBaseReader_XmlComplexTextNode: crate::System::Xml::XmlBaseReader_XmlTextNode {
        methods {
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlDeclarationNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlDeclarationNode", feature = "System+Xml+XmlBaseReader+XmlDeclarationNode")]
    class XmlBaseReader_XmlDeclarationNode: crate::System::Xml::XmlBaseReader_XmlNode {
        methods {
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlElementNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlElementNode", feature = "System+Xml+XmlBaseReader+XmlElementNode")]
    class XmlBaseReader_XmlElementNode: crate::System::Xml::XmlBaseReader_XmlNode {
        fields {
            pub endElementNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlEndElementNode>,
            pub bufferOffset: i32,
            pub NameOffset: i32,
            pub NameLength: i32,
        }
        methods {
            ctor fn New_PrefixHandle_StringHandle_ValueHandle1(prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>);
            ctor fn New_XmlBufferReader0(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor_PrefixHandle_StringHandle_ValueHandle1(prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>) = ".ctor";
            inst fn _ctor_XmlBufferReader0(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
            inst fn get_BufferOffset() -> i32;
            inst fn get_EndElement() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlEndElementNode>;
            inst fn set_BufferOffset(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlEndElementNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlEndElementNode", feature = "System+Xml+XmlBaseReader+XmlEndElementNode")]
    class XmlBaseReader_XmlEndElementNode: crate::System::Xml::XmlBaseReader_XmlNode {
        methods {
            ctor fn New(prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>);
            inst fn _ctor(prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlEndOfFileNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlEndOfFileNode", feature = "System+Xml+XmlBaseReader+XmlEndOfFileNode")]
    class XmlBaseReader_XmlEndOfFileNode: crate::System::Xml::XmlBaseReader_XmlNode {
        methods {
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlInitialNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlInitialNode", feature = "System+Xml+XmlBaseReader+XmlInitialNode")]
    class XmlBaseReader_XmlInitialNode: crate::System::Xml::XmlBaseReader_XmlNode {
        methods {
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlNode", feature = "System+Xml+XmlBaseReader+XmlNode")]
    class XmlBaseReader_XmlNode: __il::Il2CppObject {
        fields {
            pub nodeType: crate::System::Xml::XmlNodeType,
            pub prefix: __il::Gc<crate::System::Xml::PrefixHandle>,
            pub localName: __il::Gc<crate::System::Xml::StringHandle>,
            pub value: __il::Gc<crate::System::Xml::ValueHandle>,
            pub ns: __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>,
            pub hasValue: bool,
            pub canGetAttribute: bool,
            pub canMoveToElement: bool,
            pub readState: crate::System::Xml::ReadState,
            pub attributeTextNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeTextNode>,
            pub exitScope: bool,
            pub depthDelta: i32,
            pub isAtomicValue: bool,
            pub skipValue: bool,
            pub qnameType: crate::System::Xml::XmlBaseReader_QNameType,
            pub hasContent: bool,
            pub isEmptyElement: bool,
            pub quoteChar: __il::Il2CppChar,
        }
        types {
            #[cfg(feature = "System+Xml+XmlBaseReader+XmlNode+XmlNodeFlags")]
            pub XmlNodeFlags = crate::System::Xml::XmlBaseReader_XmlNode_XmlNodeFlags;
        }
        methods {
            inst fn IsLocalNameAndNamespaceUri(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsLocalName_Il2CppString0(localName: __il::Gc<__il::Il2CppString>) -> bool = "IsLocalName";
            inst fn IsLocalName_XmlDictionaryString1(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "IsLocalName";
            inst fn IsNamespaceUri_Il2CppString0(ns: __il::Gc<__il::Il2CppString>) -> bool = "IsNamespaceUri";
            inst fn IsNamespaceUri_XmlDictionaryString1(ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "IsNamespaceUri";
            inst fn IsPrefixAndLocalName(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(nodeType: crate::System::Xml::XmlNodeType, prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>, nodeFlags: crate::System::Xml::XmlBaseReader_XmlNode_XmlNodeFlags, readState: crate::System::Xml::ReadState, attributeTextNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeTextNode>, depthDelta: i32);
            inst fn TryGetLocalNameAsDictionaryString(localName: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            inst fn TryGetNamespaceUriAsDictionaryString(ns: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            inst fn TryGetValueAsDictionaryString(value: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            inst fn _ctor(nodeType: crate::System::Xml::XmlNodeType, prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>, nodeFlags: crate::System::Xml::XmlBaseReader_XmlNode_XmlNodeFlags, readState: crate::System::Xml::ReadState, attributeTextNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeTextNode>, depthDelta: i32) = ".ctor";
            inst fn get_AttributeText() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeTextNode>;
            inst fn get_CanGetAttribute() -> bool;
            inst fn get_CanMoveToElement() -> bool;
            inst fn get_DepthDelta() -> i32;
            inst fn get_ExitScope() -> bool;
            inst fn get_HasContent() -> bool;
            inst fn get_IsAtomicValue() -> bool;
            inst fn get_IsEmptyElement() -> bool;
            inst fn get_LocalName() -> __il::Gc<crate::System::Xml::StringHandle>;
            inst fn get_Namespace() -> __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>;
            inst fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Prefix() -> __il::Gc<crate::System::Xml::PrefixHandle>;
            inst fn get_QNameType() -> crate::System::Xml::XmlBaseReader_QNameType;
            inst fn get_QuoteChar() -> __il::Il2CppChar;
            inst fn get_ReadState() -> crate::System::Xml::ReadState;
            inst fn get_SkipValue() -> bool;
            inst fn get_Value() -> __il::Gc<crate::System::Xml::ValueHandle>;
            inst fn get_ValueAsString() -> __il::Gc<__il::Il2CppString>;
            inst fn set_ExitScope(value: bool);
            inst fn set_IsAtomicValue(value: bool);
            inst fn set_IsEmptyElement(value: bool);
            inst fn set_Namespace(value: __il::Gc<crate::System::Xml::XmlBaseReader_Namespace>);
            inst fn set_NodeType(value: crate::System::Xml::XmlNodeType);
            inst fn set_QNameType(value: crate::System::Xml::XmlBaseReader_QNameType);
            inst fn set_QuoteChar(value: __il::Il2CppChar);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlNode+XmlNodeFlags")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlNode/XmlNodeFlags")]
    enum XmlBaseReader_XmlNode_XmlNodeFlags: i32 {
        AtomicValue = 8i32,
        CanGetAttribute = 1i32,
        CanMoveToElement = 2i32,
        HasContent = 32i32,
        HasValue = 4i32,
        None = 0i32,
        SkipValue = 16i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlTextNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlTextNode", feature = "System+Xml+XmlBaseReader+XmlTextNode")]
    class XmlBaseReader_XmlTextNode: crate::System::Xml::XmlBaseReader_XmlNode {
        methods {
            ctor fn New(nodeType: crate::System::Xml::XmlNodeType, prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>, nodeFlags: crate::System::Xml::XmlBaseReader_XmlNode_XmlNodeFlags, readState: crate::System::Xml::ReadState, attributeTextNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeTextNode>, depthDelta: i32);
            inst fn _ctor(nodeType: crate::System::Xml::XmlNodeType, prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>, value: __il::Gc<crate::System::Xml::ValueHandle>, nodeFlags: crate::System::Xml::XmlBaseReader_XmlNode_XmlNodeFlags, readState: crate::System::Xml::ReadState, attributeTextNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeTextNode>, depthDelta: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseReader+XmlWhitespaceTextNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseReader/XmlWhitespaceTextNode", feature = "System+Xml+XmlBaseReader+XmlWhitespaceTextNode")]
    class XmlBaseReader_XmlWhitespaceTextNode: crate::System::Xml::XmlBaseReader_XmlTextNode {
        methods {
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
        }
    }
}
