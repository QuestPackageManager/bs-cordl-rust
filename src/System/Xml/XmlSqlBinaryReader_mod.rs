use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlSqlBinaryReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlSqlBinaryReader", feature = "System+Xml+XmlSqlBinaryReader")]
    class XmlSqlBinaryReader: crate::System::Xml::XmlReader {
        implements {
            crate::System::Xml::IXmlNamespaceResolver,
        }
        fields {
            pub inStrm: __il::Gc<crate::System::IO::Stream>,
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
            pub pos: i32,
            pub mark: i32,
            pub end: i32,
            pub offset: i64,
            pub eof: bool,
            pub sniffed: bool,
            pub isEmpty: bool,
            pub docState: i32,
            pub symbolTables: crate::System::Xml::XmlSqlBinaryReader_SymbolTables,
            pub xnt: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub xntFromSettings: bool,
            pub xml: __il::Gc<__il::Il2CppString>,
            pub xmlns: __il::Gc<__il::Il2CppString>,
            pub nsxmlns: __il::Gc<__il::Il2CppString>,
            pub baseUri: __il::Gc<__il::Il2CppString>,
            pub state: crate::System::Xml::XmlSqlBinaryReader_ScanState,
            pub nodetype: crate::System::Xml::XmlNodeType,
            pub token: crate::System::Xml::BinXmlToken,
            pub attrIndex: i32,
            pub qnameOther: crate::System::Xml::XmlSqlBinaryReader_QName,
            pub qnameElement: crate::System::Xml::XmlSqlBinaryReader_QName,
            pub parentNodeType: crate::System::Xml::XmlNodeType,
            pub elementStack: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlSqlBinaryReader_ElemInfo>>,
            pub elemDepth: i32,
            pub attributes: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlSqlBinaryReader_AttrInfo>>,
            pub attrHashTbl: __il::Gc<__il::Il2CppArray<i32>>,
            pub attrCount: i32,
            pub posAfterAttrs: i32,
            pub xmlspacePreserve: bool,
            pub tokLen: i32,
            pub tokDataPos: i32,
            pub hasTypedValue: bool,
            pub valueType: __il::Gc<crate::System::Type>,
            pub stringValue: __il::Gc<__il::Il2CppString>,
            pub namespaces: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NamespaceDecl>>>,
            pub prevNameInfo: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NestedBinXml>,
            pub textXmlReader: __il::Gc<crate::System::Xml::XmlReader>,
            pub closeInput: bool,
            pub checkCharacters: bool,
            pub ignoreWhitespace: bool,
            pub ignorePIs: bool,
            pub ignoreComments: bool,
            pub dtdProcessing: crate::System::Xml::DtdProcessing,
            pub hasher: __il::Gc<crate::System::Xml::SecureStringHasher>,
            pub xmlCharType: crate::System::Xml::XmlCharType,
            pub unicode: __il::Gc<crate::System::Text::Encoding>,
            pub version: u8,
        }
        types {
            #[cfg(feature = "System+Xml+XmlSqlBinaryReader+AttrInfo")]
            pub AttrInfo = crate::System::Xml::XmlSqlBinaryReader_AttrInfo;
            #[cfg(feature = "System+Xml+XmlSqlBinaryReader+ElemInfo")]
            pub ElemInfo = crate::System::Xml::XmlSqlBinaryReader_ElemInfo;
            #[cfg(feature = "System+Xml+XmlSqlBinaryReader+NamespaceDecl")]
            pub NamespaceDecl = crate::System::Xml::XmlSqlBinaryReader_NamespaceDecl;
            #[cfg(feature = "System+Xml+XmlSqlBinaryReader+NestedBinXml")]
            pub NestedBinXml = crate::System::Xml::XmlSqlBinaryReader_NestedBinXml;
            #[cfg(feature = "System+Xml+XmlSqlBinaryReader+QName")]
            pub QName = crate::System::Xml::XmlSqlBinaryReader_QName;
            #[cfg(feature = "System+Xml+XmlSqlBinaryReader+ScanState")]
            pub ScanState = crate::System::Xml::XmlSqlBinaryReader_ScanState;
            #[cfg(feature = "System+Xml+XmlSqlBinaryReader+SymbolTables")]
            pub SymbolTables = crate::System::Xml::XmlSqlBinaryReader_SymbolTables;
        }
        methods {
            inst fn AddInitNamespace(prefix: __il::Gc<__il::Il2CppString>, uri: __il::Gc<__il::Il2CppString>);
            inst fn AddName();
            inst fn AddQName();
            inst fn CDATAValue() -> __il::Gc<__il::Il2CppString>;
            inst fn CheckAllowContent();
            inst fn CheckText(attr: bool) -> crate::System::Xml::XmlNodeType;
            inst fn CheckTextIsWS() -> crate::System::Xml::XmlNodeType;
            inst fn CheckValueTokenBounds();
            inst fn ClearAttributes();
            virtual(52) fn Close();
            inst fn Fill(require: i32);
            inst fn FillAllowEOF() -> bool;
            inst fn Fill_(require: i32);
            inst fn FinishCDATA();
            inst fn FinishContentAsXXX(origPos: i32) -> i32;
            inst fn FinishEndElement();
            inst fn GenerateImpliedXmlnsAttrs();
            inst fn GenerateTokenTypeMap();
            inst fn GetAttributeText(i: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(40) fn GetAttribute_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_2(i: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetDouble(offset: i32) -> f64;
            inst fn GetInt16(pos: i32) -> i16;
            inst fn GetInt32(pos: i32) -> i32;
            inst fn GetInt64(pos: i32) -> i64;
            inst fn GetSingle(offset: i32) -> f32;
            inst fn GetString(pos: i32, cch: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetStringAligned(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, cch: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetUInt16(pos: i32) -> u16;
            inst fn GetUInt32(pos: i32) -> u32;
            inst fn GetUInt64(pos: i32) -> u64;
            inst fn GetValueConverter(typeCode: crate::System::Xml::Schema::XmlTypeCode) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            inst fn GetValueType(token: crate::System::Xml::BinXmlToken) -> __il::Gc<crate::System::Type>;
            inst fn GetXsdKatmaiTokenLength(token: crate::System::Xml::BinXmlToken) -> i32;
            inst fn GrowAttributes();
            inst fn GrowElements();
            inst fn HashCheckForDuplicateAttributes();
            inst fn ImplReadCDATA();
            inst fn ImplReadComment();
            inst fn ImplReadData(tokenType: crate::System::Xml::BinXmlToken);
            inst fn ImplReadDoctype();
            inst fn ImplReadElement();
            inst fn ImplReadEndElement();
            inst fn ImplReadEndNest();
            inst fn ImplReadNest();
            inst fn ImplReadPI();
            inst fn ImplReadXmlText();
            inst fn LocateAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> i32 = "LocateAttribute";
            inst fn LocateAttribute_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> i32 = "LocateAttribute";
            virtual(56) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(43) fn MoveToAttribute_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_2(i: i32) = "MoveToAttribute";
            virtual(48) fn MoveToElement() -> bool;
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            inst fn NameFlush();
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, data: __il::Gc<__il::Il2CppArray<u8>>, len: i32, baseUri: __il::Gc<__il::Il2CppString>, closeInput: bool, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>);
            inst fn NextToken() -> crate::System::Xml::BinXmlToken;
            inst fn NextToken1() -> crate::System::Xml::BinXmlToken;
            inst fn NextToken2(token: crate::System::Xml::BinXmlToken) -> crate::System::Xml::BinXmlToken;
            inst fn ParseMB32_(b: u8) -> i32;
            inst fn ParseMB32_0() -> i32 = "ParseMB32";
            inst fn ParseMB32_i32_1(pos: i32) -> i32 = "ParseMB32";
            inst fn ParseMB64() -> i32;
            inst fn ParseText() -> __il::Gc<__il::Il2CppString>;
            inst fn PeekNextToken() -> crate::System::Xml::BinXmlToken;
            inst fn PeekToken() -> crate::System::Xml::BinXmlToken;
            inst fn PopNamespaces(firstInScopeChain: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NamespaceDecl>);
            inst fn PositionOnAttribute(i: i32);
            inst fn PushNamespace(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, implied: bool);
            inst fn ReScanOverValue(token: crate::System::Xml::BinXmlToken);
            virtual(50) fn Read() -> bool;
            virtual(49) fn ReadAttributeValue() -> bool;
            inst fn ReadByte() -> u8;
            virtual(30) fn ReadContentAs(returnType: __il::Gc<crate::System::Type>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(22) fn ReadContentAsBoolean() -> bool;
            virtual(23) fn ReadContentAsDateTime() -> crate::System::DateTime;
            virtual(26) fn ReadContentAsDecimal() -> crate::System::Decimal;
            virtual(24) fn ReadContentAsDouble() -> f64;
            virtual(25) fn ReadContentAsFloat() -> f32;
            virtual(27) fn ReadContentAsInt() -> i32;
            virtual(28) fn ReadContentAsLong() -> i64;
            virtual(21) fn ReadContentAsObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadDoc() -> bool;
            inst fn ReadInit(skipXmlDecl: bool) -> bool;
            inst fn ReadNameRef() -> i32;
            inst fn ReadQNameRef() -> i32;
            inst fn ReadToken() -> crate::System::Xml::BinXmlToken;
            inst fn ReadUShort() -> u16;
            inst fn RescanNextToken() -> crate::System::Xml::BinXmlToken;
            virtual(58) fn ResolveEntity();
            inst fn ScanAttributes();
            inst fn ScanOverAnyValue(token: crate::System::Xml::BinXmlToken, attr: bool, checkChars: bool) -> crate::System::Xml::XmlNodeType;
            inst fn ScanOverValue(token: crate::System::Xml::BinXmlToken, attr: bool, checkChars: bool) -> crate::System::Xml::XmlNodeType;
            inst fn ScanText(start: __il::ByRefMut<i32>) -> i32;
            inst fn SetupContentAsXXX(name: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn SimpleCheckForDuplicateAttributes();
            inst fn SkipExtn();
            inst fn System_Xml_IXmlNamespaceResolver_GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>> = "System.Xml.IXmlNamespaceResolver.GetNamespacesInScope";
            inst fn System_Xml_IXmlNamespaceResolver_LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupPrefix";
            inst fn ThrowNotSupported(res: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            inst fn ThrowUnexpectedToken(token: crate::System::Xml::BinXmlToken) -> __il::Gc<crate::System::Exception>;
            inst fn ThrowXmlException_Il2CppString0(res: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception> = "ThrowXmlException";
            inst fn ThrowXmlException_Il2CppString_Il2CppString1(res: __il::Gc<__il::Il2CppString>, arg1: __il::Gc<__il::Il2CppString>, arg2: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception> = "ThrowXmlException";
            inst fn UpdateFromTextReader_0() = "UpdateFromTextReader";
            inst fn UpdateFromTextReader__cordl_bool1(needUpdate: bool) -> bool = "UpdateFromTextReader";
            inst fn ValueAs(token: crate::System::Xml::BinXmlToken, returnType: __il::Gc<crate::System::Type>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ValueAsDateTime() -> crate::System::DateTime;
            inst fn ValueAsDateTimeOffset() -> crate::System::DateTimeOffset;
            inst fn ValueAsDateTimeString() -> __il::Gc<__il::Il2CppString>;
            inst fn ValueAsDecimal() -> crate::System::Decimal;
            inst fn ValueAsDouble() -> f64;
            inst fn ValueAsLong() -> i64;
            inst fn ValueAsObject(token: crate::System::Xml::BinXmlToken, returnInternalTypes: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn ValueAsString(token: crate::System::Xml::BinXmlToken) -> __il::Gc<__il::Il2CppString>;
            inst fn ValueAsULong() -> u64;
            inst fn VerifyVersion(requiredVersion: i32, token: crate::System::Xml::BinXmlToken);
            inst fn XmlDeclValue() -> __il::Gc<__il::Il2CppString>;
            inst fn XsdKatmaiTimeScaleToValueLength(scale: u8) -> i32;
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, data: __il::Gc<__il::Il2CppArray<u8>>, len: i32, baseUri: __il::Gc<__il::Il2CppString>, closeInput: bool, settings: __il::Gc<crate::System::Xml::XmlReaderSettings>) = ".ctor";
            virtual(39) fn get_AttributeCount() -> i32;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_Depth() -> i32;
            virtual(51) fn get_EOF() -> bool;
            virtual(14) fn get_IsEmptyElement() -> bool;
            virtual(8) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(55) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(9) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(10) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(53) fn get_ReadState() -> crate::System::Xml::ReadState;
            virtual(5) fn get_Settings() -> __il::Gc<crate::System::Xml::XmlReaderSettings>;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlSqlBinaryReader+AttrInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlSqlBinaryReader/AttrInfo", feature = "System+Xml+XmlSqlBinaryReader+AttrInfo")]
    struct XmlSqlBinaryReader_AttrInfo {
        fields {
            pub name: crate::System::Xml::XmlSqlBinaryReader_QName,
            pub val: __il::Gc<__il::Il2CppString>,
            pub contentPos: i32,
            pub hashCode: i32,
            pub prevHash: i32,
        }
        methods {
            inst fn AdjustPosition(adj: i32);
            inst fn GetLocalnameAndNamespaceUri(localname: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, namespaceUri: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn GetLocalnameAndNamespaceUriAndHash(hasher: __il::Gc<crate::System::Xml::SecureStringHasher>, localname: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, namespaceUri: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> i32;
            inst fn MatchHashNS(hash: i32, localname: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MatchNS(localname: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Set_Il2CppString0(n: crate::System::Xml::XmlSqlBinaryReader_QName, v: __il::Gc<__il::Il2CppString>) = "Set";
            inst fn Set_i32_1(n: crate::System::Xml::XmlSqlBinaryReader_QName, pos: i32) = "Set";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlSqlBinaryReader+ElemInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlSqlBinaryReader/ElemInfo", feature = "System+Xml+XmlSqlBinaryReader+ElemInfo")]
    struct XmlSqlBinaryReader_ElemInfo {
        fields {
            pub name: crate::System::Xml::XmlSqlBinaryReader_QName,
            pub xmlLang: __il::Gc<__il::Il2CppString>,
            pub xmlSpace: crate::System::Xml::XmlSpace,
            pub xmlspacePreserve: bool,
            pub nsdecls: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NamespaceDecl>,
        }
        methods {
            inst fn Clear() -> __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NamespaceDecl>;
            inst fn Set(name: crate::System::Xml::XmlSqlBinaryReader_QName, xmlspacePreserve: bool);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlSqlBinaryReader+NamespaceDecl")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlSqlBinaryReader/NamespaceDecl", feature = "System+Xml+XmlSqlBinaryReader+NamespaceDecl")]
    class XmlSqlBinaryReader_NamespaceDecl: __il::Il2CppObject {
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub uri: __il::Gc<__il::Il2CppString>,
            pub scopeLink: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NamespaceDecl>,
            pub prevLink: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NamespaceDecl>,
            pub scope: i32,
            pub implied: bool,
        }
        methods {
            ctor fn New(prefix: __il::Gc<__il::Il2CppString>, nsuri: __il::Gc<__il::Il2CppString>, nextInScope: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NamespaceDecl>, prevDecl: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NamespaceDecl>, scope: i32, implied: bool);
            inst fn _ctor(prefix: __il::Gc<__il::Il2CppString>, nsuri: __il::Gc<__il::Il2CppString>, nextInScope: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NamespaceDecl>, prevDecl: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NamespaceDecl>, scope: i32, implied: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlSqlBinaryReader+NestedBinXml")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlSqlBinaryReader/NestedBinXml", feature = "System+Xml+XmlSqlBinaryReader+NestedBinXml")]
    class XmlSqlBinaryReader_NestedBinXml: __il::Il2CppObject {
        fields {
            pub symbolTables: crate::System::Xml::XmlSqlBinaryReader_SymbolTables,
            pub docState: i32,
            pub next: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NestedBinXml>,
        }
        methods {
            ctor fn New(symbolTables: crate::System::Xml::XmlSqlBinaryReader_SymbolTables, docState: i32, next: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NestedBinXml>);
            inst fn _ctor(symbolTables: crate::System::Xml::XmlSqlBinaryReader_SymbolTables, docState: i32, next: __il::Gc<crate::System::Xml::XmlSqlBinaryReader_NestedBinXml>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlSqlBinaryReader+QName")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlSqlBinaryReader/QName", feature = "System+Xml+XmlSqlBinaryReader+QName")]
    struct XmlSqlBinaryReader_QName {
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub localname: __il::Gc<__il::Il2CppString>,
            pub namespaceUri: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn CheckPrefixNS(prefix: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>);
            inst fn Clear();
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetNSHashCode(hasher: __il::Gc<crate::System::Xml::SecureStringHasher>) -> i32;
            inst fn MatchNs(lname: __il::Gc<__il::Il2CppString>, nsUri: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MatchPrefix(prefix: __il::Gc<__il::Il2CppString>, lname: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Set(prefix: __il::Gc<__il::Il2CppString>, lname: __il::Gc<__il::Il2CppString>, nsUri: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(prefix: __il::Gc<__il::Il2CppString>, lname: __il::Gc<__il::Il2CppString>, nsUri: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn op_Equality(a: crate::System::Xml::XmlSqlBinaryReader_QName, b: crate::System::Xml::XmlSqlBinaryReader_QName) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlSqlBinaryReader+ScanState")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlSqlBinaryReader/ScanState")]
    enum XmlSqlBinaryReader_ScanState: i32 {
        Doc = 0i32,
        XmlText = 1i32,
        Attr = 2i32,
        AttrVal = 3i32,
        AttrValPseudoValue = 4i32,
        Init = 5i32,
        Error = 6i32,
        _cordl_EOF = 7i32 => "EOF",
        Closed = 8i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlSqlBinaryReader+SymbolTables")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlSqlBinaryReader/SymbolTables", feature = "System+Xml+XmlSqlBinaryReader+SymbolTables")]
    struct XmlSqlBinaryReader_SymbolTables {
        fields {
            pub symtable: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub symCount: i32,
            pub qnametable: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlSqlBinaryReader_QName>>,
            pub qnameCount: i32,
        }
        methods {
            inst fn Init();
        }
    }
}
