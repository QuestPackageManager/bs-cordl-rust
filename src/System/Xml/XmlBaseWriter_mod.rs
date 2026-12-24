use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlBaseWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseWriter", feature = "System+Xml+XmlBaseWriter")]
    class XmlBaseWriter: crate::System::Xml::XmlDictionaryWriter, contract = XmlBaseWriter_Methods {
        fields {
            pub writer: __il::Gc<crate::System::Xml::XmlNodeWriter>,
            pub nsMgr: __il::Gc<crate::System::Xml::XmlBaseWriter_NamespaceManager>,
            pub elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseWriter_Element>>>,
            pub depth: i32,
            pub attributeLocalName: __il::Gc<__il::Il2CppString>,
            pub attributeValue: __il::Gc<__il::Il2CppString>,
            pub isXmlAttribute: bool,
            pub isXmlnsAttribute: bool,
            pub writeState: crate::System::Xml::WriteState,
            pub documentState: crate::System::Xml::XmlBaseWriter_DocumentState,
            pub trailBytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub trailByteCount: i32,
            pub nodeWriter: __il::Gc<crate::System::Xml::XmlStreamNodeWriter>,
            pub signingWriter: __il::Gc<crate::System::Xml::XmlSigningNodeWriter>,
            pub textFragmentWriter: __il::Gc<crate::System::Xml::XmlUTF8NodeWriter>,
            pub oldWriter: __il::Gc<crate::System::Xml::XmlNodeWriter>,
            pub oldStream: __il::Gc<crate::System::IO::Stream>,
            pub inList: bool,
        }
        types {
            #[cfg(feature = "System+Xml+XmlBaseWriter+DocumentState")]
            pub DocumentState = crate::System::Xml::XmlBaseWriter_DocumentState;
            #[cfg(feature = "System+Xml+XmlBaseWriter+Element")]
            pub Element = crate::System::Xml::XmlBaseWriter_Element;
            #[cfg(feature = "System+Xml+XmlBaseWriter+NamespaceManager")]
            pub NamespaceManager = crate::System::Xml::XmlBaseWriter_NamespaceManager;
        }
        methods {
            inst fn AutoComplete(writeState: crate::System::Xml::WriteState);
            virtual(28) fn Close();
            inst fn EndArray();
            inst fn EndComment();
            inst fn EndContent();
            inst fn EndStartElement();
            inst fn EnsureBufferBounds(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn EnterScope() -> __il::Gc<crate::System::Xml::XmlBaseWriter_Element>;
            inst fn ExitScope();
            inst fn FinishDocument();
            virtual(29) fn Flush();
            inst fn FlushBase64();
            inst fn FlushElement();
            inst fn FlushTrailBytes();
            inst fn GeneratePrefix(ns: __il::Gc<__il::Il2CppString>, xNs: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetQualifiedNamePrefix(namespaceUri: __il::Gc<__il::Il2CppString>, xNs: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> __il::Gc<__il::Il2CppString>;
            inst fn IsWhitespace(ch: __il::Il2CppChar) -> bool;
            virtual(30) fn LookupPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn SetOutput(writer: __il::Gc<crate::System::Xml::XmlStreamNodeWriter>);
            inst fn StartArray(count: i32);
            inst fn StartAttribute(prefix: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, xNs: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn StartComment();
            inst fn StartContent_0() = "StartContent";
            inst fn StartContent_Il2CppArray_i32_i32_3(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) = "StartContent";
            inst fn StartContent_Il2CppChar1(ch: __il::Il2CppChar) = "StartContent";
            inst fn StartContent_Il2CppString2(s: __il::Gc<__il::Il2CppString>) = "StartContent";
            inst fn StartElement(prefix: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, xNs: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn ThrowClosed();
            inst fn VerifyWhitespace_Il2CppArray_i32_i32_2(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) = "VerifyWhitespace";
            inst fn VerifyWhitespace_Il2CppChar0(ch: __il::Il2CppChar) = "VerifyWhitespace";
            inst fn VerifyWhitespace_Il2CppString1(s: __il::Gc<__il::Il2CppString>) = "VerifyWhitespace";
            inst fn WriteAttributeText(value: __il::Gc<__il::Il2CppString>);
            virtual(25) fn WriteBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(26) fn WriteBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(14) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            virtual(18) fn WriteCharEntity(ch: __il::Il2CppChar);
            virtual(22) fn WriteChars(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32);
            virtual(15) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            virtual(13) fn WriteEndAttribute();
            virtual(7) fn WriteEndDocument();
            virtual(10) fn WriteEndElement();
            virtual(17) fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            virtual(11) fn WriteFullEndElement();
            inst fn WritePrimitiveValue(value: __il::Gc<__il::Il2CppObject>);
            virtual(16) fn WriteProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            virtual(33) fn WriteQualifiedName_Il2CppString_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) = "WriteQualifiedName";
            virtual(51) fn WriteQualifiedName_XmlDictionaryString_XmlDictionaryString1(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteQualifiedName";
            virtual(23) fn WriteRaw_Il2CppArray_i32_i32_1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) = "WriteRaw";
            virtual(24) fn WriteRaw_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            virtual(12) fn WriteStartAttribute_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) = "WriteStartAttribute";
            virtual(47) fn WriteStartAttribute_XmlDictionaryString_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteStartAttribute";
            virtual(5) fn WriteStartDocument_0() = "WriteStartDocument";
            virtual(6) fn WriteStartDocument__cordl_bool1(standalone: bool) = "WriteStartDocument";
            virtual(9) fn WriteStartElement_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            virtual(46) fn WriteStartElement_XmlDictionaryString_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteStartElement";
            virtual(20) fn WriteString_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = "WriteString";
            virtual(50) fn WriteString_XmlDictionaryString1(value: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteString";
            virtual(21) fn WriteSurrogateCharEntity(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar);
            inst fn WriteValue_Array15(array: __il::Gc<crate::System::Array>) = "WriteValue";
            virtual(37) fn WriteValue_DateTime10(value: crate::System::DateTime) = "WriteValue";
            virtual(40) fn WriteValue_Decimal6(value: crate::System::Decimal) = "WriteValue";
            virtual(55) fn WriteValue_Guid12(value: crate::System::Guid) = "WriteValue";
            inst fn WriteValue_Il2CppArray14(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "WriteValue";
            virtual(34) fn WriteValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(35) fn WriteValue_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            virtual(56) fn WriteValue_TimeSpan13(value: crate::System::TimeSpan) = "WriteValue";
            virtual(54) fn WriteValue_UniqueId11(value: __il::Gc<crate::System::Xml::UniqueId>) = "WriteValue";
            virtual(52) fn WriteValue_XmlDictionaryString9(value: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteValue";
            virtual(36) fn WriteValue__cordl_bool5(value: bool) = "WriteValue";
            virtual(39) fn WriteValue_f32_7(value: f32) = "WriteValue";
            virtual(38) fn WriteValue_f64_8(value: f64) = "WriteValue";
            virtual(41) fn WriteValue_i32_2(value: i32) = "WriteValue";
            virtual(42) fn WriteValue_i64_3(value: i64) = "WriteValue";
            inst fn WriteValue_u64_4(value: u64) = "WriteValue";
            virtual(19) fn WriteWhitespace(whitespace: __il::Gc<__il::Il2CppString>);
            virtual(48) fn WriteXmlnsAttribute_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteXmlnsAttribute";
            virtual(49) fn WriteXmlnsAttribute_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteXmlnsAttribute";
            inst fn _ctor() = ".ctor";
            static fn get_BinHexEncoding() -> __il::Gc<crate::System::Text::BinHexEncoding>;
            inst fn get_IsClosed() -> bool;
            inst fn get_Signing() -> bool;
            virtual(27) fn get_WriteState() -> crate::System::Xml::WriteState;
            virtual(32) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(31) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseWriter+DocumentState")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseWriter/DocumentState")]
    enum XmlBaseWriter_DocumentState: u8 {
        Document = 1u8,
        End = 3u8,
        Epilog = 2u8,
        None = 0u8,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseWriter+Element")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseWriter/Element", feature = "System+Xml+XmlBaseWriter+Element")]
    class XmlBaseWriter_Element: __il::Il2CppObject {
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub localName: __il::Gc<__il::Il2CppString>,
            pub prefixId: i32,
        }
        methods {
            inst fn Clear();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PrefixId() -> i32;
            inst fn set_LocalName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Prefix(value: __il::Gc<__il::Il2CppString>);
            inst fn set_PrefixId(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseWriter+NamespaceManager")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseWriter/NamespaceManager", feature = "System+Xml+XmlBaseWriter+NamespaceManager")]
    class XmlBaseWriter_NamespaceManager: __il::Il2CppObject {
        fields {
            pub namespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseWriter_NamespaceManager_Namespace>>>,
            pub lastNameSpace: __il::Gc<crate::System::Xml::XmlBaseWriter_NamespaceManager_Namespace>,
            pub nsCount: i32,
            pub depth: i32,
            pub attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlBaseWriter_NamespaceManager_XmlAttribute>>>,
            pub attributeCount: i32,
            pub space: crate::System::Xml::XmlSpace,
            pub lang: __il::Gc<__il::Il2CppString>,
            pub namespaceBoundary: i32,
            pub nsTop: i32,
            pub defaultNamespace: __il::Gc<crate::System::Xml::XmlBaseWriter_NamespaceManager_Namespace>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlBaseWriter+NamespaceManager+Namespace")]
            pub Namespace = crate::System::Xml::XmlBaseWriter_NamespaceManager_Namespace;
            #[cfg(feature = "System+Xml+XmlBaseWriter+NamespaceManager+XmlAttribute")]
            pub XmlAttribute = crate::System::Xml::XmlBaseWriter_NamespaceManager_XmlAttribute;
        }
        methods {
            inst fn AddAttribute();
            inst fn AddLangAttribute(lang: __il::Gc<__il::Il2CppString>);
            inst fn AddNamespaceIfNotDeclared(prefix: __il::Gc<__il::Il2CppString>, uri: __il::Gc<__il::Il2CppString>, uriDictionaryString: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn AddNamespace_Il2CppString_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, uri: __il::Gc<__il::Il2CppString>, uriDictionaryString: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "AddNamespace";
            inst fn AddNamespace_XmlDictionaryString0(uri: __il::Gc<__il::Il2CppString>, uriDictionaryString: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> __il::Gc<__il::Il2CppString> = "AddNamespace";
            inst fn AddSpaceAttribute(space: crate::System::Xml::XmlSpace);
            inst fn Clear();
            inst fn Close();
            inst fn DeclareNamespaces(writer: __il::Gc<crate::System::Xml::XmlNodeWriter>);
            inst fn EnterScope();
            inst fn ExitScope();
            inst fn LookupAttributePrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn LookupPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseWriter+NamespaceManager+Namespace")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseWriter/NamespaceManager/Namespace", feature = "System+Xml+XmlBaseWriter+NamespaceManager+Namespace")]
    class XmlBaseWriter_NamespaceManager_Namespace: __il::Il2CppObject {
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub xNs: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub depth: i32,
            pub prefixChar: __il::Il2CppChar,
        }
        methods {
            inst fn Clear();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Depth() -> i32;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PrefixChar() -> __il::Il2CppChar;
            inst fn get_Uri() -> __il::Gc<__il::Il2CppString>;
            inst fn get_UriDictionaryString() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn set_Depth(value: i32);
            inst fn set_Prefix(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Uri(value: __il::Gc<__il::Il2CppString>);
            inst fn set_UriDictionaryString(value: __il::Gc<crate::System::Xml::XmlDictionaryString>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBaseWriter+NamespaceManager+XmlAttribute")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBaseWriter/NamespaceManager/XmlAttribute", feature = "System+Xml+XmlBaseWriter+NamespaceManager+XmlAttribute")]
    class XmlBaseWriter_NamespaceManager_XmlAttribute: __il::Il2CppObject {
        fields {
            pub space: crate::System::Xml::XmlSpace,
            pub lang: __il::Gc<__il::Il2CppString>,
            pub depth: i32,
        }
        methods {
            inst fn Clear();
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
