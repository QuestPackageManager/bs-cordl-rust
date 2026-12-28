use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+DtdParser")]
cordl_type! {
    #[il2cpp("System.Xml", "DtdParser", feature = "System+Xml+DtdParser")]
    class DtdParser: __il::Il2CppObject {
        implements {
            crate::System::Xml::IDtdParser,
        }
        fields {
            pub readerAdapter: __il::Gc<crate::System::Xml::IDtdParserAdapter>,
            pub readerAdapterWithValidation: __il::Gc<crate::System::Xml::IDtdParserAdapterWithValidation>,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub schemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>,
            pub xmlCharType: crate::System::Xml::XmlCharType,
            pub systemId: __il::Gc<__il::Il2CppString>,
            pub publicId: __il::Gc<__il::Il2CppString>,
            pub normalize: bool,
            pub validate: bool,
            pub supportNamespaces: bool,
            pub v1Compat: bool,
            pub chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub charsUsed: i32,
            pub curPos: i32,
            pub scanningFunction: crate::System::Xml::DtdParser_ScanningFunction,
            pub nextScaningFunction: crate::System::Xml::DtdParser_ScanningFunction,
            pub savedScanningFunction: crate::System::Xml::DtdParser_ScanningFunction,
            pub whitespaceSeen: bool,
            pub tokenStartPos: i32,
            pub colonPos: i32,
            pub internalSubsetValueSb: __il::Gc<crate::System::Text::StringBuilder>,
            pub externalEntitiesDepth: i32,
            pub currentEntityId: i32,
            pub freeFloatingDtd: bool,
            pub hasFreeFloatingInternalSubset: bool,
            pub stringBuilder: __il::Gc<crate::System::Text::StringBuilder>,
            pub condSectionDepth: i32,
            pub literalLineInfo: crate::System::Xml::LineInfo,
            pub literalQuoteChar: __il::Il2CppChar,
            pub documentBaseUri: __il::Gc<__il::Il2CppString>,
            pub externalDtdBaseUri: __il::Gc<__il::Il2CppString>,
            pub undeclaredNotations: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Xml::DtdParser_UndeclaredNotation>>>,
            pub condSectionEntityIds: __il::Gc<__il::Il2CppArray<i32>>,
        }
        types {
            #[cfg(feature = "System+Xml+DtdParser+LiteralType")]
            pub LiteralType = crate::System::Xml::DtdParser_LiteralType;
            #[cfg(feature = "System+Xml+DtdParser+ParseElementOnlyContent_LocalFrame")]
            pub ParseElementOnlyContent_LocalFrame = crate::System::Xml::DtdParser_ParseElementOnlyContent_LocalFrame;
            #[cfg(feature = "System+Xml+DtdParser+ScanningFunction")]
            pub ScanningFunction = crate::System::Xml::DtdParser_ScanningFunction;
            #[cfg(feature = "System+Xml+DtdParser+Token")]
            pub Token = crate::System::Xml::DtdParser_Token;
            #[cfg(feature = "System+Xml+DtdParser+UndeclaredNotation")]
            pub UndeclaredNotation = crate::System::Xml::DtdParser_UndeclaredNotation;
        }
        methods {
            inst fn AddUndeclaredNotation(notationName: __il::Gc<__il::Il2CppString>);
            static fn Create() -> __il::Gc<crate::System::Xml::IDtdParser>;
            inst fn EatPublicKeyword() -> bool;
            inst fn EatSystemKeyword() -> bool;
            inst fn GetNameQualified(canHavePrefix: bool) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn GetNameString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetNmtokenString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetToken(needWhiteSpace: bool) -> crate::System::Xml::DtdParser_Token;
            inst fn GetValue() -> __il::Gc<__il::Il2CppString>;
            inst fn GetValueWithStrippedSpaces() -> __il::Gc<__il::Il2CppString>;
            inst fn HandleEntityEnd(inLiteral: bool) -> bool;
            inst fn HandleEntityReference_XmlQualifiedName__cordl_bool1(entityName: __il::Gc<crate::System::Xml::XmlQualifiedName>, paramEntity: bool, inLiteral: bool, inAttribute: bool) -> bool = "HandleEntityReference";
            inst fn HandleEntityReference__cordl_bool0(paramEntity: bool, inLiteral: bool, inAttribute: bool) -> bool = "HandleEntityReference";
            inst fn Initialize(readerAdapter: __il::Gc<crate::System::Xml::IDtdParserAdapter>);
            inst fn InitializeFreeFloatingDtd(baseUri: __il::Gc<__il::Il2CppString>, docTypeName: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>, adapter: __il::Gc<crate::System::Xml::IDtdParserAdapter>);
            inst fn IsAttributeValueType(token: crate::System::Xml::DtdParser_Token) -> bool;
            inst fn LoadParsingBuffer();
            ctor fn New();
            inst fn OnUnexpectedError();
            inst fn Parse(saveInternalSubset: bool);
            inst fn ParseAttlistDecl();
            inst fn ParseAttlistDefault(attrDef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>, ignoreErrors: bool);
            inst fn ParseAttlistType(attrDef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>, elementDecl: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>, ignoreErrors: bool);
            inst fn ParseComment();
            inst fn ParseCondSection();
            inst fn ParseElementDecl();
            inst fn ParseElementMixedContent(pcv: __il::Gc<crate::System::Xml::Schema::ParticleContentValidator>, startParenEntityId: i32);
            inst fn ParseElementOnlyContent(pcv: __il::Gc<crate::System::Xml::Schema::ParticleContentValidator>, startParenEntityId: i32);
            inst fn ParseEntityDecl();
            inst fn ParseExternalId(idTokenType: crate::System::Xml::DtdParser_Token, declType: crate::System::Xml::DtdParser_Token, publicId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, systemId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn ParseExternalSubset();
            inst fn ParseFreeFloatingDtd();
            inst fn ParseHowMany(pcv: __il::Gc<crate::System::Xml::Schema::ParticleContentValidator>);
            inst fn ParseInDocumentDtd(saveInternalSubset: bool);
            inst fn ParseInternalSubset();
            inst fn ParseNotationDecl();
            inst fn ParsePI();
            inst fn ParseSubset();
            inst fn ParseUnexpectedToken(startPos: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadData() -> i32;
            inst fn ReadDataInName() -> bool;
            inst fn SaveParsingBuffer_0() = "SaveParsingBuffer";
            inst fn SaveParsingBuffer_i32_1(internalSubsetValueEndPos: i32) = "SaveParsingBuffer";
            inst fn ScanAttlist1() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanAttlist2() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanAttlist3() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanAttlist4() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanAttlist5() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanAttlist6() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanAttlist7() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanClosingTag() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanCondSection1() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanCondSection2() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanCondSection3() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanDoctype1() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanDoctype2() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanElement1() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanElement2() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanElement3() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanElement4() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanElement5() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanElement6() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanElement7() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanEntity1() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanEntity2() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanEntity3() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanEntityName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn ScanLiteral(literalType: crate::System::Xml::DtdParser_LiteralType) -> crate::System::Xml::DtdParser_Token;
            inst fn ScanName();
            inst fn ScanNameExpected() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanNmtoken();
            inst fn ScanNmtokenExpected() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanNotation1() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanPublicId1() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanPublicId2() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanQNameExpected() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanQName_0() = "ScanQName";
            inst fn ScanQName__cordl_bool1(isQName: bool) = "ScanQName";
            inst fn ScanSubsetContent() -> crate::System::Xml::DtdParser_Token;
            inst fn ScanSystemId() -> crate::System::Xml::DtdParser_Token;
            inst fn SendValidationEvent_XmlSeverityType_Il2CppString_Il2CppString1(severity: crate::System::Xml::Schema::XmlSeverityType, code: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSeverityType_XmlSchemaException2(severity: crate::System::Xml::Schema::XmlSeverityType, e: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>) = "SendValidationEvent";
            inst fn SendValidationEvent_i32_XmlSeverityType_Il2CppString_Il2CppString0(pos: i32, severity: crate::System::Xml::Schema::XmlSeverityType, code: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) = "SendValidationEvent";
            static fn StripSpaces(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn System_Xml_IDtdParser_ParseFreeFloatingDtd(baseUri: __il::Gc<__il::Il2CppString>, docTypeName: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>, adapter: __il::Gc<crate::System::Xml::IDtdParserAdapter>) -> __il::Gc<crate::System::Xml::IDtdInfo> = "System.Xml.IDtdParser.ParseFreeFloatingDtd";
            inst fn System_Xml_IDtdParser_ParseInternalDtd(adapter: __il::Gc<crate::System::Xml::IDtdParserAdapter>, saveInternalSubset: bool) -> __il::Gc<crate::System::Xml::IDtdInfo> = "System.Xml.IDtdParser.ParseInternalDtd";
            inst fn ThrowInvalidChar_Il2CppArray_i32_1(data: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, length: i32, invCharPos: i32) = "ThrowInvalidChar";
            inst fn ThrowInvalidChar_i32_Il2CppString0(pos: i32, data: __il::Gc<__il::Il2CppString>, invCharPos: i32) = "ThrowInvalidChar";
            inst fn ThrowUnexpectedToken_Il2CppString1(pos: i32, expectedToken1: __il::Gc<__il::Il2CppString>, expectedToken2: __il::Gc<__il::Il2CppString>) = "ThrowUnexpectedToken";
            inst fn ThrowUnexpectedToken_i32_Il2CppString0(pos: i32, expectedToken: __il::Gc<__il::Il2CppString>) = "ThrowUnexpectedToken";
            inst fn Throw_Il2CppString_i32_i32_3(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32) = "Throw";
            inst fn Throw_i32_0(curPos: i32, res: __il::Gc<__il::Il2CppString>) = "Throw";
            inst fn Throw_i32_Il2CppArray2(curPos: i32, res: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = "Throw";
            inst fn Throw_i32_Il2CppString1(curPos: i32, res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) = "Throw";
            inst fn VerifyEntityReference(entityName: __il::Gc<crate::System::Xml::XmlQualifiedName>, paramEntity: bool, mustBeDeclared: bool, inAttribute: bool) -> __il::Gc<crate::System::Xml::Schema::SchemaEntity>;
            inst fn _ctor() = ".ctor";
            inst fn get_BaseUriStr() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IgnoreEntityReferences() -> bool;
            inst fn get_LineNo() -> i32;
            inst fn get_LinePos() -> i32;
            inst fn get_Normalize() -> bool;
            inst fn get_ParsingInternalSubset() -> bool;
            inst fn get_ParsingTopLevelMarkup() -> bool;
            inst fn get_SaveInternalSubsetValue() -> bool;
            inst fn get_SupportNamespaces() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+DtdParser+LiteralType")]
cordl_type! {
    #[il2cpp("System.Xml", "DtdParser/LiteralType")]
    enum DtdParser_LiteralType: i32 {
        AttributeValue = 0i32,
        EntityReplText = 1i32,
        SystemOrPublicID = 2i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+DtdParser+ParseElementOnlyContent_LocalFrame")]
cordl_type! {
    #[il2cpp("System.Xml", "DtdParser/ParseElementOnlyContent_LocalFrame", feature = "System+Xml+DtdParser+ParseElementOnlyContent_LocalFrame")]
    class DtdParser_ParseElementOnlyContent_LocalFrame: __il::Il2CppObject {
        fields {
            pub startParenEntityId: i32,
            pub parsingSchema: crate::System::Xml::DtdParser_Token,
        }
        methods {
            ctor fn New(startParentEntityIdParam: i32);
            inst fn _ctor(startParentEntityIdParam: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+DtdParser+ScanningFunction")]
cordl_type! {
    #[il2cpp("System.Xml", "DtdParser/ScanningFunction")]
    enum DtdParser_ScanningFunction: i32 {
        SubsetContent = 0i32,
        Name = 1i32,
        QName = 2i32,
        Nmtoken = 3i32,
        Doctype1 = 4i32,
        Doctype2 = 5i32,
        Element1 = 6i32,
        Element2 = 7i32,
        Element3 = 8i32,
        Element4 = 9i32,
        Element5 = 10i32,
        Element6 = 11i32,
        Element7 = 12i32,
        Attlist1 = 13i32,
        Attlist2 = 14i32,
        Attlist3 = 15i32,
        Attlist4 = 16i32,
        Attlist5 = 17i32,
        Attlist6 = 18i32,
        Attlist7 = 19i32,
        Entity1 = 20i32,
        Entity2 = 21i32,
        Entity3 = 22i32,
        Notation1 = 23i32,
        CondSection1 = 24i32,
        CondSection2 = 25i32,
        CondSection3 = 26i32,
        Literal = 27i32,
        SystemId = 28i32,
        PublicId1 = 29i32,
        PublicId2 = 30i32,
        ClosingTag = 31i32,
        ParamEntitySpace = 32i32,
        None = 33i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+DtdParser+Token")]
cordl_type! {
    #[il2cpp("System.Xml", "DtdParser/Token")]
    enum DtdParser_Token: i32 {
        CDATA = 0i32,
        _cordl_ID = 1i32 => "ID",
        IDREF = 2i32,
        IDREFS = 3i32,
        ENTITY = 4i32,
        ENTITIES = 5i32,
        NMTOKEN = 6i32,
        NMTOKENS = 7i32,
        NOTATION = 8i32,
        None = 9i32,
        PERef = 10i32,
        AttlistDecl = 11i32,
        ElementDecl = 12i32,
        EntityDecl = 13i32,
        NotationDecl = 14i32,
        Comment = 15i32,
        PI = 16i32,
        CondSectionStart = 17i32,
        CondSectionEnd = 18i32,
        Eof = 19i32,
        REQUIRED = 20i32,
        IMPLIED = 21i32,
        FIXED = 22i32,
        QName = 23i32,
        Name = 24i32,
        Nmtoken = 25i32,
        Quote = 26i32,
        LeftParen = 27i32,
        RightParen = 28i32,
        GreaterThan = 29i32,
        Or = 30i32,
        LeftBracket = 31i32,
        RightBracket = 32i32,
        PUBLIC = 33i32,
        SYSTEM = 34i32,
        Literal = 35i32,
        DOCTYPE = 36i32,
        NData = 37i32,
        Percent = 38i32,
        Star = 39i32,
        QMark = 40i32,
        Plus = 41i32,
        PCDATA = 42i32,
        Comma = 43i32,
        ANY = 44i32,
        EMPTY = 45i32,
        IGNORE = 46i32,
        INCLUDE = 47i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+DtdParser+UndeclaredNotation")]
cordl_type! {
    #[il2cpp("System.Xml", "DtdParser/UndeclaredNotation", feature = "System+Xml+DtdParser+UndeclaredNotation")]
    class DtdParser_UndeclaredNotation: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub lineNo: i32,
            pub linePos: i32,
            pub next: __il::Gc<crate::System::Xml::DtdParser_UndeclaredNotation>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32) = ".ctor";
        }
    }
}
