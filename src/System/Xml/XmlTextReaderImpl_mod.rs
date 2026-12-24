use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl", feature = "System+Xml+XmlTextReaderImpl")]
    class XmlTextReaderImpl: crate::System::Xml::XmlReader {
        implements {
            crate::System::Xml::IXmlLineInfo,
            crate::System::Xml::IXmlNamespaceResolver,
        }
        fields {
            pub useAsync: bool,
            pub laterInitParam: __il::Gc<crate::System::Xml::XmlTextReaderImpl_LaterInitParam>,
            pub xmlCharType: crate::System::Xml::XmlCharType,
            pub ps: crate::System::Xml::XmlTextReaderImpl_ParsingState,
            pub parsingFunction: crate::System::Xml::XmlTextReaderImpl_ParsingFunction,
            pub nextParsingFunction: crate::System::Xml::XmlTextReaderImpl_ParsingFunction,
            pub nextNextParsingFunction: crate::System::Xml::XmlTextReaderImpl_ParsingFunction,
            pub nodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>>>,
            pub curNode: __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>,
            pub index: i32,
            pub curAttrIndex: i32,
            pub attrCount: i32,
            pub attrHashtable: i32,
            pub attrDuplWalkCount: i32,
            pub attrNeedNamespaceLookup: bool,
            pub fullAttrCleanup: bool,
            pub attrDuplSortingArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>>>,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub nameTableFromSettings: bool,
            pub xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>,
            pub url: __il::Gc<__il::Il2CppString>,
            pub normalize: bool,
            pub supportNamespaces: bool,
            pub whitespaceHandling: crate::System::Xml::WhitespaceHandling,
            pub dtdProcessing: crate::System::Xml::DtdProcessing,
            pub entityHandling: crate::System::Xml::EntityHandling,
            pub ignorePIs: bool,
            pub ignoreComments: bool,
            pub checkCharacters: bool,
            pub lineNumberOffset: i32,
            pub linePositionOffset: i32,
            pub closeInput: bool,
            pub maxCharactersInDocument: i64,
            pub maxCharactersFromEntities: i64,
            pub v1Compat: bool,
            pub namespaceManager: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
            pub lastPrefix: __il::Gc<__il::Il2CppString>,
            pub xmlContext: __il::Gc<crate::System::Xml::XmlTextReaderImpl_XmlContext>,
            pub parsingStatesStack: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlTextReaderImpl_ParsingState>>,
            pub parsingStatesStackTop: i32,
            pub reportedBaseUri: __il::Gc<__il::Il2CppString>,
            pub reportedEncoding: __il::Gc<crate::System::Text::Encoding>,
            pub dtdInfo: __il::Gc<crate::System::Xml::IDtdInfo>,
            pub fragmentType: crate::System::Xml::XmlNodeType,
            pub fragmentParserContext: __il::Gc<crate::System::Xml::XmlParserContext>,
            pub fragment: bool,
            pub incReadDecoder: __il::Gc<crate::System::Xml::IncrementalReadDecoder>,
            pub incReadState: crate::System::Xml::XmlTextReaderImpl_IncrementalReadState,
            pub incReadLineInfo: crate::System::Xml::LineInfo,
            pub binHexDecoder: __il::Gc<crate::System::Xml::BinHexDecoder>,
            pub base64Decoder: __il::Gc<crate::System::Xml::Base64Decoder>,
            pub incReadDepth: i32,
            pub incReadLeftStartPos: i32,
            pub incReadLeftEndPos: i32,
            pub attributeValueBaseEntityId: i32,
            pub emptyEntityInAttributeResolved: bool,
            pub validationEventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>,
            pub onDefaultAttributeUse: __il::Gc<crate::System::Xml::XmlTextReaderImpl_OnDefaultAttributeUseDelegate>,
            pub validatingReaderCompatFlag: bool,
            pub addDefaultAttributesAndNormalize: bool,
            pub stringBuilder: __il::Gc<crate::System::Text::StringBuilder>,
            pub rootElementParsed: bool,
            pub standalone: bool,
            pub nextEntityId: i32,
            pub parsingMode: crate::System::Xml::XmlTextReaderImpl_ParsingMode,
            pub readState: crate::System::Xml::ReadState,
            pub lastEntity: __il::Gc<crate::System::Xml::IDtdEntityInfo>,
            pub afterResetState: bool,
            pub documentStartBytePos: i32,
            pub readValueOffset: i32,
            pub charactersInDocument: i64,
            pub charactersFromEntities: i64,
            pub currentEntities: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::IDtdEntityInfo>, __il::Gc<crate::System::Xml::IDtdEntityInfo>>>,
            pub disableUndeclaredEntityCheck: bool,
            pub outerReader: __il::Gc<crate::System::Xml::XmlReader>,
            pub xmlResolverIsSet: bool,
            pub Xml: __il::Gc<__il::Il2CppString>,
            pub XmlNs: __il::Gc<__il::Il2CppString>,
            pub parseText_dummyTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Tuple_4<i32, i32, i32, bool>>>>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+DtdDefaultAttributeInfoToNodeDataComparer")]
            pub DtdDefaultAttributeInfoToNodeDataComparer = crate::System::Xml::XmlTextReaderImpl_DtdDefaultAttributeInfoToNodeDataComparer;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+DtdParserProxy")]
            pub DtdParserProxy = crate::System::Xml::XmlTextReaderImpl_DtdParserProxy;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+EntityExpandType")]
            pub EntityExpandType = crate::System::Xml::XmlTextReaderImpl_EntityExpandType;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+EntityType")]
            pub EntityType = crate::System::Xml::XmlTextReaderImpl_EntityType;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+IncrementalReadState")]
            pub IncrementalReadState = crate::System::Xml::XmlTextReaderImpl_IncrementalReadState;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+InitInputType")]
            pub InitInputType = crate::System::Xml::XmlTextReaderImpl_InitInputType;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+LaterInitParam")]
            pub LaterInitParam = crate::System::Xml::XmlTextReaderImpl_LaterInitParam;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+NoNamespaceManager")]
            pub NoNamespaceManager = crate::System::Xml::XmlTextReaderImpl_NoNamespaceManager;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+NodeData")]
            pub NodeData = crate::System::Xml::XmlTextReaderImpl_NodeData;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+OnDefaultAttributeUseDelegate")]
            pub OnDefaultAttributeUseDelegate = crate::System::Xml::XmlTextReaderImpl_OnDefaultAttributeUseDelegate;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+ParsingFunction")]
            pub ParsingFunction = crate::System::Xml::XmlTextReaderImpl_ParsingFunction;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+ParsingMode")]
            pub ParsingMode = crate::System::Xml::XmlTextReaderImpl_ParsingMode;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+ParsingState")]
            pub ParsingState = crate::System::Xml::XmlTextReaderImpl_ParsingState;
            #[cfg(feature = "System+Xml+XmlTextReaderImpl+XmlContext")]
            pub XmlContext = crate::System::Xml::XmlTextReaderImpl_XmlContext;
        }
        methods {
            inst fn AddAttributeChunkToList(attr: __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>, chunk: __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>, lastChunk: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>>);
            inst fn AddAttributeNoChecks(name: __il::Gc<__il::Il2CppString>, attrDepth: i32) -> __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>;
            inst fn AddAttribute_Il2CppString_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>, nameWPrefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData> = "AddAttribute";
            inst fn AddAttribute_i32_i32_0(endNamePos: i32, colonPos: i32) -> __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData> = "AddAttribute";
            inst fn AddDefaultAttributeDtd(defAttrInfo: __il::Gc<crate::System::Xml::IDtdDefaultAttributeInfo>, definedInDtd: bool, nameSortedNodeData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>>>) -> bool;
            inst fn AddDefaultAttributeInternal(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32, valueLineNo: i32, valueLinePos: i32, isXmlAttribute: bool) -> __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>;
            inst fn AddDefaultAttributeNonDtd(attrDef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>) -> bool;
            inst fn AddDefaultAttributesAndNormalize();
            inst fn AddNamespace(prefix: __il::Gc<__il::Il2CppString>, uri: __il::Gc<__il::Il2CppString>, attr: __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>);
            inst fn AddNode(nodeIndex: i32, nodeDepth: i32) -> __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>;
            static fn AdjustLineInfo_Il2CppArray_i32__cordl_bool_ByRefMut0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startPos: i32, endPos: i32, isNormalized: bool, lineInfo: __il::ByRefMut<crate::System::Xml::LineInfo>) = "AdjustLineInfo";
            static fn AdjustLineInfo_Il2CppObject__cordl_bool_ByRefMut2(pChars: __il::Gc<__il::Il2CppObject>, length: i32, isNormalized: bool, lineInfo: __il::ByRefMut<crate::System::Xml::LineInfo>) = "AdjustLineInfo";
            static fn AdjustLineInfo_Il2CppString_i32__cordl_bool_ByRefMut1(str: __il::Gc<__il::Il2CppString>, startPos: i32, endPos: i32, isNormalized: bool, lineInfo: __il::ByRefMut<crate::System::Xml::LineInfo>) = "AdjustLineInfo";
            inst fn AllocNode(nodeIndex: i32, nodeDepth: i32) -> __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>;
            inst fn AttributeDuplCheck();
            inst fn AttributeNamespaceLookup();
            static fn BlockCopy(src: __il::Gc<__il::Il2CppArray<u8>>, srcOffset: i32, dst: __il::Gc<__il::Il2CppArray<u8>>, dstOffset: i32, count: i32);
            static fn BlockCopyChars(src: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, srcOffset: i32, dst: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, dstOffset: i32, count: i32);
            inst fn ChangeCurrentNodeType(newNodeType: crate::System::Xml::XmlNodeType);
            inst fn CheckEncoding(newEncodingName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::Encoding>;
            virtual(52) fn Close_0() = "Close";
            inst fn Close__cordl_bool1(closeInput: bool) = "Close";
            inst fn DetectEncoding() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn DtdParserProxy_OnNewLine(pos: i32);
            inst fn DtdParserProxy_OnPublicId(publicId: __il::Gc<__il::Il2CppString>, keywordLineInfo: crate::System::Xml::LineInfo, publicLiteralLineInfo: crate::System::Xml::LineInfo);
            inst fn DtdParserProxy_OnSystemId(systemId: __il::Gc<__il::Il2CppString>, keywordLineInfo: crate::System::Xml::LineInfo, systemLiteralLineInfo: crate::System::Xml::LineInfo);
            inst fn DtdParserProxy_ParseComment(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn DtdParserProxy_ParseNamedCharRef(expand: bool, internalSubsetBuilder: __il::Gc<crate::System::Text::StringBuilder>) -> i32;
            inst fn DtdParserProxy_ParseNumericCharRef(internalSubsetBuilder: __il::Gc<crate::System::Text::StringBuilder>) -> i32;
            inst fn DtdParserProxy_ParsePI(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn DtdParserProxy_PopEntity(oldEntity: __il::ByRefMut<__il::Gc<crate::System::Xml::IDtdEntityInfo>>, newEntityId: __il::ByRefMut<i32>) -> bool;
            inst fn DtdParserProxy_PushEntity(entity: __il::Gc<crate::System::Xml::IDtdEntityInfo>, entityId: __il::ByRefMut<i32>) -> bool;
            inst fn DtdParserProxy_PushExternalSubset(systemId: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn DtdParserProxy_PushInternalDtd(baseUri: __il::Gc<__il::Il2CppString>, internalDtd: __il::Gc<__il::Il2CppString>);
            inst fn DtdParserProxy_ReadData() -> i32;
            inst fn DtdParserProxy_Throw(e: __il::Gc<crate::System::Exception>);
            inst fn EatWhitespaces(sb: __il::Gc<crate::System::Text::StringBuilder>) -> i32;
            inst fn ElementNamespaceLookup();
            inst fn FinishAttributeValueIterator();
            inst fn FinishIncrementalRead();
            inst fn FinishInit();
            inst fn FinishInitStream();
            inst fn FinishInitTextReader();
            inst fn FinishInitUriString();
            inst fn FinishOtherValueIterator();
            inst fn FinishPartialValue();
            inst fn FinishReadContentAsBinary();
            inst fn FinishReadElementContentAsBinary();
            inst fn FinishReadValueChunk();
            inst fn FullAttributeCleanup();
            virtual(40) fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_2(i: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetChars(maxCharsCount: i32) -> i32;
            inst fn GetIndexOfAttributeWithPrefix(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetIndexOfAttributeWithoutPrefix(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn GetResolver() -> __il::Gc<crate::System::Xml::XmlResolver>;
            inst fn GetTempResolver() -> __il::Gc<crate::System::Xml::XmlResolver>;
            inst fn GetTextNodeType(orChars: i32) -> crate::System::Xml::XmlNodeType;
            inst fn GetWhitespaceType() -> crate::System::Xml::XmlNodeType;
            inst fn HandleEntityEnd(checkEntityNesting: bool) -> bool;
            inst fn HandleEntityReference(isInAttributeValue: bool, expandType: crate::System::Xml::XmlTextReaderImpl_EntityExpandType, charRefEndPos: __il::ByRefMut<i32>) -> crate::System::Xml::XmlTextReaderImpl_EntityType;
            inst fn HandleGeneralEntityReference(name: __il::Gc<__il::Il2CppString>, isInAttributeValue: bool, pushFakeEntityIfNullResolver: bool, entityStartLinePos: i32) -> crate::System::Xml::XmlTextReaderImpl_EntityType;
            inst fn HasLineInfo() -> bool;
            inst fn IncrementalRead() -> i32;
            inst fn InitBase64Decoder();
            inst fn InitBinHexDecoder();
            inst fn InitFragmentReader(fragmentType: crate::System::Xml::XmlNodeType, parserContext: __il::Gc<crate::System::Xml::XmlParserContext>, allowXmlDeclFragment: bool);
            inst fn InitReadContentAsBinary() -> bool;
            inst fn InitStreamInput_Il2CppString_Stream_Encoding1(baseUriStr: __il::Gc<__il::Il2CppString>, stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = "InitStreamInput";
            inst fn InitStreamInput_Stream_Encoding0(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = "InitStreamInput";
            inst fn InitStreamInput_Uri_Il2CppString_Stream_Encoding3(baseUri: __il::Gc<crate::System::Uri>, baseUriStr: __il::Gc<__il::Il2CppString>, stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = "InitStreamInput";
            inst fn InitStreamInput_Uri_Il2CppString_Stream_Il2CppArray_i32_Encoding4(baseUri: __il::Gc<crate::System::Uri>, baseUriStr: __il::Gc<__il::Il2CppString>, stream: __il::Gc<crate::System::IO::Stream>, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteCount: i32, encoding: __il::Gc<crate::System::Text::Encoding>) = "InitStreamInput";
            inst fn InitStreamInput_Uri_Stream_Encoding2(baseUri: __il::Gc<crate::System::Uri>, stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = "InitStreamInput";
            inst fn InitStringInput(baseUriStr: __il::Gc<__il::Il2CppString>, originalEncoding: __il::Gc<crate::System::Text::Encoding>, str: __il::Gc<__il::Il2CppString>);
            inst fn InitTextReaderInput_TextReader0(baseUriStr: __il::Gc<__il::Il2CppString>, input: __il::Gc<crate::System::IO::TextReader>) = "InitTextReaderInput";
            inst fn InitTextReaderInput_Uri_TextReader1(baseUriStr: __il::Gc<__il::Il2CppString>, baseUri: __il::Gc<crate::System::Uri>, input: __il::Gc<crate::System::IO::TextReader>) = "InitTextReaderInput";
            inst fn InvalidCharRecovery(bytesCount: __il::ByRefMut<i32>, charsCount: __il::ByRefMut<i32>);
            virtual(56) fn LookupNamespace_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "LookupNamespace";
            inst fn LookupNamespace_XmlTextReaderImpl_NodeData1(node: __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>) -> __il::Gc<__il::Il2CppString> = "LookupNamespace";
            inst fn LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn MoveOffEntityReference();
            virtual(43) fn MoveToAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_2(i: i32) = "MoveToAttribute";
            virtual(48) fn MoveToElement() -> bool;
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            inst fn MoveToNextContentNode(moveIfOnContentNode: bool) -> bool;
            ctor fn New_Il2CppString_Stream_XmlNameTable3(url: __il::Gc<__il::Il2CppString>, input: __il::Gc<crate::System::IO::Stream>, nt: __il::Gc<crate::System::Xml::XmlNameTable>);
            ctor fn New_Il2CppString_TextReader_XmlNameTable6(url: __il::Gc<__il::Il2CppString>, input: __il::Gc<crate::System::IO::TextReader>, nt: __il::Gc<crate::System::Xml::XmlNameTable>);
            ctor fn New_Il2CppString_XmlNodeType_XmlParserContext7(xmlFragment: __il::Gc<__il::Il2CppString>, fragType: crate::System::Xml::XmlNodeType, context: __il::Gc<crate::System::Xml::XmlParserContext>);
            ctor fn New_Il2CppString_XmlParserContext8(xmlFragment: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Xml::XmlParserContext>);
            ctor fn New_Il2CppString_XmlParserContext_XmlReaderSettings11(xmlFragment: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Xml::XmlParserContext>, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>);
            ctor fn New_Stream2(input: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_Stream_Il2CppArray_i32_XmlReaderSettings_Uri_Il2CppString_XmlParserContext__cordl_bool9(stream: __il::Gc<crate::System::IO::Stream>, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteCount: i32, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>, baseUri: __il::Gc<crate::System::Uri>, baseUriStr: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Xml::XmlParserContext>, closeInput: bool);
            ctor fn New_TextReader4(input: __il::Gc<crate::System::IO::TextReader>);
            ctor fn New_TextReader_XmlNameTable5(input: __il::Gc<crate::System::IO::TextReader>, nt: __il::Gc<crate::System::Xml::XmlNameTable>);
            ctor fn New_TextReader_XmlReaderSettings_Il2CppString_XmlParserContext10(input: __il::Gc<crate::System::IO::TextReader>, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>, baseUriStr: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Xml::XmlParserContext>);
            ctor fn New_XmlNameTable0(nt: __il::Gc<crate::System::Xml::XmlNameTable>);
            ctor fn New_XmlResolver_XmlReaderSettings_XmlParserContext1(resolver: __il::Gc<crate::System::Xml::XmlResolver>, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>, context: __il::Gc<crate::System::Xml::XmlParserContext>);
            inst fn OnDefaultNamespaceDecl(attr: __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>);
            inst fn OnEof();
            inst fn OnNamespaceDecl(attr: __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>);
            inst fn OnNewLine(pos: i32);
            inst fn OnXmlReservedAttribute(attr: __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>);
            inst fn OpenAndPush(uri: __il::Gc<crate::System::Uri>) -> bool;
            inst fn OpenUrl();
            inst fn OpenUrlDelegate(xmlResolver: __il::Gc<__il::Il2CppObject>);
            inst fn ParseAttributeValueChunk() -> bool;
            inst fn ParseAttributeValueSlow(curPos: i32, quoteChar: __il::Il2CppChar, attr: __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>);
            inst fn ParseAttributes();
            inst fn ParseCData();
            inst fn ParseCDataOrComment_ByRefMut_ByRefMut1(_cordl_type: crate::System::Xml::XmlNodeType, outStartPos: __il::ByRefMut<i32>, outEndPos: __il::ByRefMut<i32>) -> bool = "ParseCDataOrComment";
            inst fn ParseCDataOrComment_XmlNodeType0(_cordl_type: crate::System::Xml::XmlNodeType) = "ParseCDataOrComment";
            inst fn ParseCharRefInline(startPos: i32, charCount: __il::ByRefMut<i32>, entityType: __il::ByRefMut<crate::System::Xml::XmlTextReaderImpl_EntityType>) -> i32;
            inst fn ParseComment() -> bool;
            inst fn ParseDoctypeDecl() -> bool;
            inst fn ParseDocumentContent() -> bool;
            inst fn ParseDtd();
            inst fn ParseDtdFromParserContext();
            inst fn ParseElement();
            inst fn ParseElementContent() -> bool;
            inst fn ParseEndElement();
            inst fn ParseEntityName() -> __il::Gc<__il::Il2CppString>;
            inst fn ParseEntityReference();
            inst fn ParseFragmentAttribute() -> bool;
            inst fn ParseName() -> i32;
            inst fn ParseNamedCharRef(expand: bool, internalSubsetBuilder: __il::Gc<crate::System::Text::StringBuilder>) -> i32;
            inst fn ParseNamedCharRefInline(startPos: i32, expand: bool, internalSubsetBuilder: __il::Gc<crate::System::Text::StringBuilder>) -> i32;
            inst fn ParseNumericCharRef(expand: bool, internalSubsetBuilder: __il::Gc<crate::System::Text::StringBuilder>, entityType: __il::ByRefMut<crate::System::Xml::XmlTextReaderImpl_EntityType>) -> i32;
            inst fn ParseNumericCharRefInline(startPos: i32, expand: bool, internalSubsetBuilder: __il::Gc<crate::System::Text::StringBuilder>, charCount: __il::ByRefMut<i32>, entityType: __il::ByRefMut<crate::System::Xml::XmlTextReaderImpl_EntityType>) -> i32;
            inst fn ParsePIValue(outStartPos: __il::ByRefMut<i32>, outEndPos: __il::ByRefMut<i32>) -> bool;
            inst fn ParsePI_0() -> bool = "ParsePI";
            inst fn ParsePI_StringBuilder1(piInDtdStringBuilder: __il::Gc<crate::System::Text::StringBuilder>) -> bool = "ParsePI";
            inst fn ParseQName_ByRefMut0(colonPos: __il::ByRefMut<i32>) -> i32 = "ParseQName";
            inst fn ParseQName__cordl_bool_i32_ByRefMut1(isQName: bool, startOffset: i32, colonPos: __il::ByRefMut<i32>) -> i32 = "ParseQName";
            inst fn ParseRootLevelWhitespace() -> bool;
            inst fn ParseText_0() -> bool = "ParseText";
            inst fn ParseText_ByRefMut_ByRefMut_ByRefMut1(startPos: __il::ByRefMut<i32>, endPos: __il::ByRefMut<i32>, outOrChars: __il::ByRefMut<i32>) -> bool = "ParseText";
            inst fn ParseUnexpectedToken_1() -> __il::Gc<__il::Il2CppString> = "ParseUnexpectedToken";
            inst fn ParseUnexpectedToken_i32_0(pos: i32) -> __il::Gc<__il::Il2CppString> = "ParseUnexpectedToken";
            inst fn ParseXmlDeclaration(isTextDecl: bool) -> bool;
            inst fn ParseXmlDeclarationFragment();
            inst fn PopElementContext();
            inst fn PopEntity();
            inst fn PopParsingState();
            inst fn PopXmlContext();
            inst fn ProcessDtdFromParserContext(context: __il::Gc<crate::System::Xml::XmlParserContext>);
            inst fn PushExternalEntity(entity: __il::Gc<crate::System::Xml::IDtdEntityInfo>) -> bool;
            inst fn PushExternalEntityOrSubset(publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, baseUri: __il::Gc<crate::System::Uri>, entityName: __il::Gc<__il::Il2CppString>);
            inst fn PushInternalEntity(entity: __il::Gc<crate::System::Xml::IDtdEntityInfo>);
            inst fn PushParsingState();
            inst fn PushXmlContext();
            inst fn ReThrow(e: __il::Gc<crate::System::Exception>, lineNo: i32, linePos: i32);
            virtual(50) fn Read() -> bool;
            virtual(49) fn ReadAttributeValue() -> bool;
            virtual(60) fn ReadContentAsBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(61) fn ReadContentAsBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            inst fn ReadContentAsBinary(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            inst fn ReadData() -> i32;
            inst fn ReadDataInName(pos: __il::ByRefMut<i32>) -> bool;
            virtual(64) fn ReadString() -> __il::Gc<__il::Il2CppString>;
            virtual(63) fn ReadValueChunk(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32;
            inst fn RegisterConsumedCharacters(characters: i64, inEntityReference: bool);
            inst fn RegisterEntity(entity: __il::Gc<crate::System::Xml::IDtdEntityInfo>);
            inst fn ResetAttributes();
            virtual(58) fn ResolveEntity();
            inst fn SendValidationEvent_Il2CppString_Il2CppString_i32_i32_0(severity: crate::System::Xml::Schema::XmlSeverityType, code: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSchemaException1(severity: crate::System::Xml::Schema::XmlSeverityType, exception: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>) = "SendValidationEvent";
            inst fn SetDtdInfo(newDtdInfo: __il::Gc<crate::System::Xml::IDtdInfo>);
            inst fn SetErrorState();
            inst fn SetupEncoding(encoding: __il::Gc<crate::System::Text::Encoding>);
            inst fn SetupEndEntityNodeInAttribute();
            inst fn SetupEndEntityNodeInContent();
            inst fn SetupFromParserContext(context: __il::Gc<crate::System::Xml::XmlParserContext>, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>);
            inst fn SetupReadContentAsBinaryState(inReadBinaryFunction: crate::System::Xml::XmlTextReaderImpl_ParsingFunction);
            inst fn ShiftBuffer(sourcePos: i32, destPos: i32, count: i32);
            virtual(54) fn Skip();
            inst fn SkipDtd();
            inst fn SkipPartialTextValue();
            inst fn SkipPublicOrSystemIdLiteral();
            inst fn SkipUntil(stopChar: __il::Il2CppChar, recognizeLiterals: bool);
            static fn StripSpaces_Il2CppArray_i32_ByRefMut1(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, len: __il::ByRefMut<i32>) = "StripSpaces";
            static fn StripSpaces_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "StripSpaces";
            inst fn SwitchEncoding(newEncoding: __il::Gc<crate::System::Text::Encoding>);
            inst fn SwitchEncodingToUTF8();
            inst fn System_Xml_IXmlNamespaceResolver_GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>> = "System.Xml.IXmlNamespaceResolver.GetNamespacesInScope";
            inst fn System_Xml_IXmlNamespaceResolver_LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupNamespace";
            inst fn System_Xml_IXmlNamespaceResolver_LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupPrefix";
            inst fn ThrowExpectingWhitespace(pos: i32);
            inst fn ThrowInvalidChar(data: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, length: i32, invCharPos: i32);
            inst fn ThrowTagMismatch(startTag: __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>);
            inst fn ThrowUnclosedElements();
            inst fn ThrowUnexpectedToken_Il2CppString1(expectedToken1: __il::Gc<__il::Il2CppString>) = "ThrowUnexpectedToken";
            inst fn ThrowUnexpectedToken_Il2CppString_Il2CppString3(expectedToken1: __il::Gc<__il::Il2CppString>, expectedToken2: __il::Gc<__il::Il2CppString>) = "ThrowUnexpectedToken";
            inst fn ThrowUnexpectedToken_i32_Il2CppString0(pos: i32, expectedToken: __il::Gc<__il::Il2CppString>) = "ThrowUnexpectedToken";
            inst fn ThrowUnexpectedToken_i32_Il2CppString_Il2CppString2(pos: i32, expectedToken1: __il::Gc<__il::Il2CppString>, expectedToken2: __il::Gc<__il::Il2CppString>) = "ThrowUnexpectedToken";
            inst fn ThrowWithoutLineInfo_Il2CppArray_Exception2(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, innerException: __il::Gc<crate::System::Exception>) = "ThrowWithoutLineInfo";
            inst fn ThrowWithoutLineInfo_Il2CppString0(res: __il::Gc<__il::Il2CppString>) = "ThrowWithoutLineInfo";
            inst fn ThrowWithoutLineInfo_Il2CppString1(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) = "ThrowWithoutLineInfo";
            inst fn Throw_Exception10(e: __il::Gc<crate::System::Exception>) = "Throw";
            inst fn Throw_Il2CppString3(res: __il::Gc<__il::Il2CppString>) = "Throw";
            inst fn Throw_Il2CppString_Il2CppArray7(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = "Throw";
            inst fn Throw_Il2CppString_Il2CppArray_Exception9(res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, innerException: __il::Gc<crate::System::Exception>) = "Throw";
            inst fn Throw_Il2CppString_Il2CppString5(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) = "Throw";
            inst fn Throw_Il2CppString_Il2CppString_Exception8(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = "Throw";
            inst fn Throw_Il2CppString_Il2CppString_i32_i32_6(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32) = "Throw";
            inst fn Throw_Il2CppString_i32_i32_4(res: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32) = "Throw";
            inst fn Throw_i32_Il2CppString2(pos: i32, res: __il::Gc<__il::Il2CppString>) = "Throw";
            inst fn Throw_i32_Il2CppString_Il2CppArray1(pos: i32, res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = "Throw";
            inst fn Throw_i32_Il2CppString_Il2CppString0(pos: i32, res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) = "Throw";
            inst fn UnDecodeChars();
            inst fn UnregisterEntity();
            inst fn UriEqual(uri1: __il::Gc<crate::System::Uri>, uri1Str: __il::Gc<__il::Il2CppString>, uri2Str: __il::Gc<__il::Il2CppString>, resolver: __il::Gc<crate::System::Xml::XmlResolver>) -> bool;
            inst fn ZeroEndingStream(pos: i32) -> bool;
            inst fn _ctor_Il2CppString_Stream_XmlNameTable3(url: __il::Gc<__il::Il2CppString>, input: __il::Gc<crate::System::IO::Stream>, nt: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            inst fn _ctor_Il2CppString_TextReader_XmlNameTable6(url: __il::Gc<__il::Il2CppString>, input: __il::Gc<crate::System::IO::TextReader>, nt: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            inst fn _ctor_Il2CppString_XmlNodeType_XmlParserContext7(xmlFragment: __il::Gc<__il::Il2CppString>, fragType: crate::System::Xml::XmlNodeType, context: __il::Gc<crate::System::Xml::XmlParserContext>) = ".ctor";
            inst fn _ctor_Il2CppString_XmlParserContext8(xmlFragment: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Xml::XmlParserContext>) = ".ctor";
            inst fn _ctor_Il2CppString_XmlParserContext_XmlReaderSettings11(xmlFragment: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Xml::XmlParserContext>, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>) = ".ctor";
            inst fn _ctor_Stream2(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_Stream_Il2CppArray_i32_XmlReaderSettings_Uri_Il2CppString_XmlParserContext__cordl_bool9(stream: __il::Gc<crate::System::IO::Stream>, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteCount: i32, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>, baseUri: __il::Gc<crate::System::Uri>, baseUriStr: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Xml::XmlParserContext>, closeInput: bool) = ".ctor";
            inst fn _ctor_TextReader4(input: __il::Gc<crate::System::IO::TextReader>) = ".ctor";
            inst fn _ctor_TextReader_XmlNameTable5(input: __il::Gc<crate::System::IO::TextReader>, nt: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            inst fn _ctor_TextReader_XmlReaderSettings_Il2CppString_XmlParserContext10(input: __il::Gc<crate::System::IO::TextReader>, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>, baseUriStr: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Xml::XmlParserContext>) = ".ctor";
            inst fn _ctor_XmlNameTable0(nt: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            inst fn _ctor_XmlResolver_XmlReaderSettings_XmlParserContext1(resolver: __il::Gc<crate::System::Xml::XmlResolver>, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>, context: __il::Gc<crate::System::Xml::XmlParserContext>) = ".ctor";
            virtual(39) fn get_AttributeCount() -> i32;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(59) fn get_CanReadBinaryContent() -> bool;
            virtual(62) fn get_CanReadValueChunk() -> bool;
            virtual(57) fn get_CanResolveEntity() -> bool;
            virtual(12) fn get_Depth() -> i32;
            virtual(75) fn get_DtdInfo() -> __il::Gc<crate::System::Xml::IDtdInfo>;
            inst fn get_DtdParserProxy_BaseUri() -> __il::Gc<crate::System::Uri>;
            inst fn get_DtdParserProxy_CurrentPosition() -> i32;
            inst fn get_DtdParserProxy_DtdValidation() -> bool;
            inst fn get_DtdParserProxy_EntityStackLength() -> i32;
            inst fn get_DtdParserProxy_IsEntityEolNormalized() -> bool;
            inst fn get_DtdParserProxy_IsEof() -> bool;
            inst fn get_DtdParserProxy_LineNo() -> i32;
            inst fn get_DtdParserProxy_LineStartPosition() -> i32;
            inst fn get_DtdParserProxy_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            inst fn get_DtdParserProxy_NamespaceResolver() -> __il::Gc<crate::System::Xml::IXmlNamespaceResolver>;
            inst fn get_DtdParserProxy_Namespaces() -> bool;
            inst fn get_DtdParserProxy_Normalization() -> bool;
            inst fn get_DtdParserProxy_ParsingBuffer() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            inst fn get_DtdParserProxy_ParsingBufferLength() -> i32;
            inst fn get_DtdParserProxy_V1CompatibilityMode() -> bool;
            inst fn get_DtdParserProxy_ValidationEventHandling() -> __il::Gc<crate::System::Xml::IValidationEventHandling>;
            inst fn get_DtdValidation() -> bool;
            virtual(51) fn get_EOF() -> bool;
            inst fn get_FragmentType() -> crate::System::Xml::XmlNodeType;
            inst fn get_InAttributeValueIterator() -> bool;
            inst fn get_InEntity() -> bool;
            inst fn get_InternalTypedValue() -> __il::Gc<__il::Il2CppObject>;
            virtual(15) fn get_IsDefault() -> bool;
            virtual(14) fn get_IsEmptyElement() -> bool;
            inst fn get_IsResolverNull() -> bool;
            inst fn get_IsResolverSet() -> bool;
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
            virtual(5) fn get_Settings() -> __il::Gc<crate::System::Xml::XmlReaderSettings>;
            inst fn get_StandAlone() -> bool;
            inst fn get_V1Compat() -> bool;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn get_WhitespaceHandling() -> crate::System::Xml::WhitespaceHandling;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
            inst fn set_DisableUndeclaredEntityCheck(value: bool);
            inst fn set_DtdParserProxy_CurrentPosition(value: i32);
            inst fn set_EntityHandling(value: crate::System::Xml::EntityHandling);
            inst fn set_InternalSchemaType(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_InternalTypedValue(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_Namespaces(value: bool);
            inst fn set_Normalization(value: bool);
            inst fn set_OnDefaultAttributeUse(value: __il::Gc<crate::System::Xml::XmlTextReaderImpl_OnDefaultAttributeUseDelegate>);
            inst fn set_OuterReader(value: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn set_ValidationEventHandling(value: __il::Gc<crate::System::Xml::IValidationEventHandling>);
            inst fn set_WhitespaceHandling(value: crate::System::Xml::WhitespaceHandling);
            inst fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
            inst fn set_XmlValidatingReaderCompatibilityMode(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Xml+XmlTextReaderImpl+DtdDefaultAttributeInfoToNodeDataComparer"
)]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/DtdDefaultAttributeInfoToNodeDataComparer", feature = "System+Xml+XmlTextReaderImpl+DtdDefaultAttributeInfoToNodeDataComparer")]
    class XmlTextReaderImpl_DtdDefaultAttributeInfoToNodeDataComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<__il::Gc<__il::Il2CppObject>>,
        }
        methods {
            inst fn Compare(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::System::Collections::Generic::IComparer_1<__il::Gc<__il::Il2CppObject>>>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+DtdParserProxy")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/DtdParserProxy", feature = "System+Xml+XmlTextReaderImpl+DtdParserProxy")]
    class XmlTextReaderImpl_DtdParserProxy: __il::Il2CppObject {
        implements {
            crate::System::Xml::IDtdParserAdapter,
            crate::System::Xml::IDtdParserAdapterV1,
            crate::System::Xml::IDtdParserAdapterWithValidation,
        }
        fields {
            pub reader: __il::Gc<crate::System::Xml::XmlTextReaderImpl>,
        }
        methods {
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlTextReaderImpl>);
            inst fn System_Xml_IDtdParserAdapterV1_get_Namespaces() -> bool = "System.Xml.IDtdParserAdapterV1.get_Namespaces";
            inst fn System_Xml_IDtdParserAdapterV1_get_Normalization() -> bool = "System.Xml.IDtdParserAdapterV1.get_Normalization";
            inst fn System_Xml_IDtdParserAdapterV1_get_V1CompatibilityMode() -> bool = "System.Xml.IDtdParserAdapterV1.get_V1CompatibilityMode";
            inst fn System_Xml_IDtdParserAdapterWithValidation_get_DtdValidation() -> bool = "System.Xml.IDtdParserAdapterWithValidation.get_DtdValidation";
            inst fn System_Xml_IDtdParserAdapterWithValidation_get_ValidationEventHandling() -> __il::Gc<crate::System::Xml::IValidationEventHandling> = "System.Xml.IDtdParserAdapterWithValidation.get_ValidationEventHandling";
            inst fn System_Xml_IDtdParserAdapter_OnNewLine(pos: i32) = "System.Xml.IDtdParserAdapter.OnNewLine";
            inst fn System_Xml_IDtdParserAdapter_OnPublicId(publicId: __il::Gc<__il::Il2CppString>, keywordLineInfo: crate::System::Xml::LineInfo, publicLiteralLineInfo: crate::System::Xml::LineInfo) = "System.Xml.IDtdParserAdapter.OnPublicId";
            inst fn System_Xml_IDtdParserAdapter_OnSystemId(systemId: __il::Gc<__il::Il2CppString>, keywordLineInfo: crate::System::Xml::LineInfo, systemLiteralLineInfo: crate::System::Xml::LineInfo) = "System.Xml.IDtdParserAdapter.OnSystemId";
            inst fn System_Xml_IDtdParserAdapter_ParseComment(sb: __il::Gc<crate::System::Text::StringBuilder>) = "System.Xml.IDtdParserAdapter.ParseComment";
            inst fn System_Xml_IDtdParserAdapter_ParseNamedCharRef(expand: bool, internalSubsetBuilder: __il::Gc<crate::System::Text::StringBuilder>) -> i32 = "System.Xml.IDtdParserAdapter.ParseNamedCharRef";
            inst fn System_Xml_IDtdParserAdapter_ParseNumericCharRef(internalSubsetBuilder: __il::Gc<crate::System::Text::StringBuilder>) -> i32 = "System.Xml.IDtdParserAdapter.ParseNumericCharRef";
            inst fn System_Xml_IDtdParserAdapter_ParsePI(sb: __il::Gc<crate::System::Text::StringBuilder>) = "System.Xml.IDtdParserAdapter.ParsePI";
            inst fn System_Xml_IDtdParserAdapter_PopEntity(oldEntity: __il::ByRefMut<__il::Gc<crate::System::Xml::IDtdEntityInfo>>, newEntityId: __il::ByRefMut<i32>) -> bool = "System.Xml.IDtdParserAdapter.PopEntity";
            inst fn System_Xml_IDtdParserAdapter_PushEntity(entity: __il::Gc<crate::System::Xml::IDtdEntityInfo>, entityId: __il::ByRefMut<i32>) -> bool = "System.Xml.IDtdParserAdapter.PushEntity";
            inst fn System_Xml_IDtdParserAdapter_PushExternalSubset(systemId: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>) -> bool = "System.Xml.IDtdParserAdapter.PushExternalSubset";
            inst fn System_Xml_IDtdParserAdapter_PushInternalDtd(baseUri: __il::Gc<__il::Il2CppString>, internalDtd: __il::Gc<__il::Il2CppString>) = "System.Xml.IDtdParserAdapter.PushInternalDtd";
            inst fn System_Xml_IDtdParserAdapter_ReadData() -> i32 = "System.Xml.IDtdParserAdapter.ReadData";
            inst fn System_Xml_IDtdParserAdapter_Throw(e: __il::Gc<crate::System::Exception>) = "System.Xml.IDtdParserAdapter.Throw";
            inst fn System_Xml_IDtdParserAdapter_get_BaseUri() -> __il::Gc<crate::System::Uri> = "System.Xml.IDtdParserAdapter.get_BaseUri";
            inst fn System_Xml_IDtdParserAdapter_get_CurrentPosition() -> i32 = "System.Xml.IDtdParserAdapter.get_CurrentPosition";
            inst fn System_Xml_IDtdParserAdapter_get_EntityStackLength() -> i32 = "System.Xml.IDtdParserAdapter.get_EntityStackLength";
            inst fn System_Xml_IDtdParserAdapter_get_IsEntityEolNormalized() -> bool = "System.Xml.IDtdParserAdapter.get_IsEntityEolNormalized";
            inst fn System_Xml_IDtdParserAdapter_get_IsEof() -> bool = "System.Xml.IDtdParserAdapter.get_IsEof";
            inst fn System_Xml_IDtdParserAdapter_get_LineNo() -> i32 = "System.Xml.IDtdParserAdapter.get_LineNo";
            inst fn System_Xml_IDtdParserAdapter_get_LineStartPosition() -> i32 = "System.Xml.IDtdParserAdapter.get_LineStartPosition";
            inst fn System_Xml_IDtdParserAdapter_get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable> = "System.Xml.IDtdParserAdapter.get_NameTable";
            inst fn System_Xml_IDtdParserAdapter_get_NamespaceResolver() -> __il::Gc<crate::System::Xml::IXmlNamespaceResolver> = "System.Xml.IDtdParserAdapter.get_NamespaceResolver";
            inst fn System_Xml_IDtdParserAdapter_get_ParsingBuffer() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>> = "System.Xml.IDtdParserAdapter.get_ParsingBuffer";
            inst fn System_Xml_IDtdParserAdapter_get_ParsingBufferLength() -> i32 = "System.Xml.IDtdParserAdapter.get_ParsingBufferLength";
            inst fn System_Xml_IDtdParserAdapter_set_CurrentPosition(value: i32) = "System.Xml.IDtdParserAdapter.set_CurrentPosition";
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlTextReaderImpl>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+EntityExpandType")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/EntityExpandType")]
    enum XmlTextReaderImpl_EntityExpandType: i32 {
        All = 0i32,
        OnlyCharacter = 2i32,
        OnlyGeneral = 1i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+EntityType")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/EntityType")]
    enum XmlTextReaderImpl_EntityType: i32 {
        CharacterDec = 0i32,
        CharacterHex = 1i32,
        CharacterNamed = 2i32,
        Expanded = 3i32,
        ExpandedInAttribute = 7i32,
        FakeExpanded = 5i32,
        Skipped = 4i32,
        Unexpanded = 6i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+IncrementalReadState")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/IncrementalReadState")]
    enum XmlTextReaderImpl_IncrementalReadState: i32 {
        AttributeValue = 6i32,
        Attributes = 5i32,
        CDATA = 3i32,
        Comment = 4i32,
        End = 9i32,
        EndElement = 8i32,
        PI = 2i32,
        ReadContentAsBinary_End = 14i32,
        ReadContentAsBinary_OnCachedValue = 12i32,
        ReadContentAsBinary_OnPartialValue = 13i32,
        ReadData = 7i32,
        ReadValueChunk_OnCachedValue = 10i32,
        ReadValueChunk_OnPartialValue = 11i32,
        StartTag = 1i32,
        Text = 0i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+InitInputType")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/InitInputType")]
    enum XmlTextReaderImpl_InitInputType: i32 {
        Invalid = 3i32,
        Stream = 1i32,
        TextReader = 2i32,
        UriString = 0i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+LaterInitParam")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/LaterInitParam", feature = "System+Xml+XmlTextReaderImpl+LaterInitParam")]
    class XmlTextReaderImpl_LaterInitParam: __il::Il2CppObject {
        fields {
            pub useAsync: bool,
            pub inputStream: __il::Gc<crate::System::IO::Stream>,
            pub inputBytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub inputByteCount: i32,
            pub inputbaseUri: __il::Gc<crate::System::Uri>,
            pub inputUriStr: __il::Gc<__il::Il2CppString>,
            pub inputUriResolver: __il::Gc<crate::System::Xml::XmlResolver>,
            pub inputContext: __il::Gc<crate::System::Xml::XmlParserContext>,
            pub inputTextReader: __il::Gc<crate::System::IO::TextReader>,
            pub initType: crate::System::Xml::XmlTextReaderImpl_InitInputType,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+NoNamespaceManager")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/NoNamespaceManager", feature = "System+Xml+XmlTextReaderImpl+NoNamespaceManager")]
    class XmlTextReaderImpl_NoNamespaceManager: crate::System::Xml::XmlNamespaceManager {
        methods {
            virtual(12) fn AddNamespace(prefix: __il::Gc<__il::Il2CppString>, uri: __il::Gc<__il::Il2CppString>);
            virtual(14) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(15) fn GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            virtual(16) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn LookupPrefix(uri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(11) fn PopScope() -> bool;
            virtual(10) fn PushScope();
            virtual(13) fn RemoveNamespace(prefix: __il::Gc<__il::Il2CppString>, uri: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_DefaultNamespace() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+NodeData")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/NodeData", feature = "System+Xml+XmlTextReaderImpl+NodeData")]
    class XmlTextReaderImpl_NodeData: __il::Il2CppObject {
        implements {
            crate::System::IComparable,
        }
        fields {
            pub _cordl_type: crate::System::Xml::XmlNodeType,
            pub localName: __il::Gc<__il::Il2CppString>,
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub nameWPrefix: __il::Gc<__il::Il2CppString>,
            pub value: __il::Gc<__il::Il2CppString>,
            pub chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub valueStartPos: i32,
            pub valueLength: i32,
            pub lineInfo: crate::System::Xml::LineInfo,
            pub lineInfo2: crate::System::Xml::LineInfo,
            pub quoteChar: __il::Il2CppChar,
            pub depth: i32,
            pub isEmptyOrDefault: bool,
            pub entityId: i32,
            pub xmlContextPushed: bool,
            pub nextAttrValueChunk: __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>,
            pub schemaType: __il::Gc<__il::Il2CppObject>,
            pub typedValue: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn AdjustLineInfo(valueOffset: i32, isNormalized: bool, lineInfo: __il::ByRefMut<crate::System::Xml::LineInfo>);
            inst fn Clear(_cordl_type: crate::System::Xml::XmlNodeType);
            inst fn ClearName();
            inst fn CopyToBinary(decoder: __il::Gc<crate::System::Xml::IncrementalReadDecoder>, valueOffset: i32) -> i32;
            inst fn CopyTo_Il2CppArray_i32_i32_1(valueOffset: i32, buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, length: i32) -> i32 = "CopyTo";
            inst fn CopyTo_StringBuilder0(valueOffset: i32, sb: __il::Gc<crate::System::Text::StringBuilder>) = "CopyTo";
            inst fn CreateNameWPrefix(nt: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetNameWPrefix(nt: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn OnBufferInvalidated();
            inst fn SetLineInfo(lineNo: i32, linePos: i32);
            inst fn SetLineInfo2(lineNo: i32, linePos: i32);
            inst fn SetNamedNode_Il2CppString_Il2CppString1(_cordl_type: crate::System::Xml::XmlNodeType, localName: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>, nameWPrefix: __il::Gc<__il::Il2CppString>) = "SetNamedNode";
            inst fn SetNamedNode_XmlNodeType_Il2CppString0(_cordl_type: crate::System::Xml::XmlNodeType, localName: __il::Gc<__il::Il2CppString>) = "SetNamedNode";
            inst fn SetValueNode_Il2CppArray_i32_i32_1(_cordl_type: crate::System::Xml::XmlNodeType, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startPos: i32, len: i32) = "SetValueNode";
            inst fn SetValueNode_Il2CppString0(_cordl_type: crate::System::Xml::XmlNodeType, value: __il::Gc<__il::Il2CppString>) = "SetValueNode";
            inst fn SetValue_Il2CppArray_i32_i32_1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startPos: i32, len: i32) = "SetValue";
            inst fn SetValue_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = "SetValue";
            inst fn System_IComparable_CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "System.IComparable.CompareTo";
            inst fn TrimSpacesInValue();
            inst fn _ctor() = ".ctor";
            inst fn get_IsDefaultAttribute() -> bool;
            inst fn get_IsEmptyElement() -> bool;
            inst fn get_LineNo() -> i32;
            inst fn get_LinePos() -> i32;
            static fn get_None() -> __il::Gc<crate::System::Xml::XmlTextReaderImpl_NodeData>;
            inst fn get_StringValue() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ValueBuffered() -> bool;
            inst fn set_IsDefaultAttribute(value: bool);
            inst fn set_IsEmptyElement(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+OnDefaultAttributeUseDelegate")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/OnDefaultAttributeUseDelegate", feature = "System+Xml+XmlTextReaderImpl+OnDefaultAttributeUseDelegate")]
    class XmlTextReaderImpl_OnDefaultAttributeUseDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(defaultAttribute: __il::Gc<crate::System::Xml::IDtdDefaultAttributeInfo>, coreReader: __il::Gc<crate::System::Xml::XmlTextReaderImpl>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+ParsingFunction")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/ParsingFunction")]
    enum XmlTextReaderImpl_ParsingFunction: i32 {
        AfterResolveEmptyEntityInContent = 18i32,
        AfterResolveEntityInContent = 17i32,
        DocumentContent = 5i32,
        ElementContent = 0i32,
        EntityReference = 13i32,
        Eof = 11i32,
        Error = 10i32,
        FragmentAttribute = 15i32,
        GoToEof = 20i32,
        InIncrementalRead = 14i32,
        InReadAttributeValue = 22i32,
        InReadContentAsBinary = 24i32,
        InReadElementContentAsBinary = 25i32,
        InReadValueChunk = 23i32,
        MoveToElementContent = 6i32,
        NoData = 1i32,
        OpenUrl = 2i32,
        PartialTextValue = 21i32,
        PopElementContext = 7i32,
        PopEmptyElementContext = 8i32,
        ReaderClosed = 12i32,
        ReportEndEntity = 16i32,
        ResetAttributesRootLevel = 9i32,
        SwitchToInteractive = 3i32,
        SwitchToInteractiveXmlDecl = 4i32,
        XmlDeclarationFragment = 19i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+ParsingMode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/ParsingMode")]
    enum XmlTextReaderImpl_ParsingMode: i32 {
        Full = 0i32,
        SkipContent = 2i32,
        SkipNode = 1i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+ParsingState")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/ParsingState", feature = "System+Xml+XmlTextReaderImpl+ParsingState")]
    struct XmlTextReaderImpl_ParsingState {
        fields {
            pub chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub charPos: i32,
            pub charsUsed: i32,
            pub encoding: __il::Gc<crate::System::Text::Encoding>,
            pub appendMode: bool,
            pub stream: __il::Gc<crate::System::IO::Stream>,
            pub decoder: __il::Gc<crate::System::Text::Decoder>,
            pub bytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub bytePos: i32,
            pub bytesUsed: i32,
            pub textReader: __il::Gc<crate::System::IO::TextReader>,
            pub lineNo: i32,
            pub lineStartPos: i32,
            pub baseUriStr: __il::Gc<__il::Il2CppString>,
            pub baseUri: __il::Gc<crate::System::Uri>,
            pub isEof: bool,
            pub isStreamEof: bool,
            pub entity: __il::Gc<crate::System::Xml::IDtdEntityInfo>,
            pub entityId: i32,
            pub eolNormalized: bool,
            pub entityResolvedManually: bool,
        }
        methods {
            inst fn Clear();
            inst fn Close(closeInput: bool);
            inst fn get_LineNo() -> i32;
            inst fn get_LinePos() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextReaderImpl+XmlContext")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextReaderImpl/XmlContext", feature = "System+Xml+XmlTextReaderImpl+XmlContext")]
    class XmlTextReaderImpl_XmlContext: __il::Il2CppObject {
        fields {
            pub xmlSpace: crate::System::Xml::XmlSpace,
            pub xmlLang: __il::Gc<__il::Il2CppString>,
            pub defaultNamespace: __il::Gc<__il::Il2CppString>,
            pub previousContext: __il::Gc<crate::System::Xml::XmlTextReaderImpl_XmlContext>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_XmlTextReaderImpl_XmlContext1(previousContext: __il::Gc<crate::System::Xml::XmlTextReaderImpl_XmlContext>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlTextReaderImpl_XmlContext1(previousContext: __il::Gc<crate::System::Xml::XmlTextReaderImpl_XmlContext>) = ".ctor";
        }
    }
}
