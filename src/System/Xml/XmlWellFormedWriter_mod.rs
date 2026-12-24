use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter", feature = "System+Xml+XmlWellFormedWriter")]
    class XmlWellFormedWriter: crate::System::Xml::XmlWriter {
        fields {
            pub writer: __il::Gc<crate::System::Xml::XmlWriter>,
            pub rawWriter: __il::Gc<crate::System::Xml::XmlRawWriter>,
            pub predefinedNamespaces: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>,
            pub nsStack: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlWellFormedWriter_Namespace>>,
            pub nsTop: i32,
            pub nsHashtable: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
            pub useNsHashtable: bool,
            pub elemScopeStack: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlWellFormedWriter_ElementScope>>,
            pub elemTop: i32,
            pub attrStack: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlWellFormedWriter_AttrName>>,
            pub attrCount: i32,
            pub attrHashTable: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
            pub specAttr: crate::System::Xml::XmlWellFormedWriter_SpecialAttribute,
            pub attrValueCache: __il::Gc<crate::System::Xml::XmlWellFormedWriter_AttributeValueCache>,
            pub curDeclPrefix: __il::Gc<__il::Il2CppString>,
            pub stateTable: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlWellFormedWriter_State>>,
            pub currentState: crate::System::Xml::XmlWellFormedWriter_State,
            pub checkCharacters: bool,
            pub omitDuplNamespaces: bool,
            pub writeEndDocumentOnClose: bool,
            pub conformanceLevel: crate::System::Xml::ConformanceLevel,
            pub dtdWritten: bool,
            pub xmlDeclFollows: bool,
            pub xmlCharType: crate::System::Xml::XmlCharType,
            pub hasher: __il::Gc<crate::System::Xml::SecureStringHasher>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+AttrName")]
            pub AttrName = crate::System::Xml::XmlWellFormedWriter_AttrName;
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+AttributeValueCache")]
            pub AttributeValueCache = crate::System::Xml::XmlWellFormedWriter_AttributeValueCache;
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+ElementScope")]
            pub ElementScope = crate::System::Xml::XmlWellFormedWriter_ElementScope;
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+Namespace")]
            pub Namespace = crate::System::Xml::XmlWellFormedWriter_Namespace;
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+NamespaceKind")]
            pub NamespaceKind = crate::System::Xml::XmlWellFormedWriter_NamespaceKind;
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+NamespaceResolverProxy")]
            pub NamespaceResolverProxy = crate::System::Xml::XmlWellFormedWriter_NamespaceResolverProxy;
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+SpecialAttribute")]
            pub SpecialAttribute = crate::System::Xml::XmlWellFormedWriter_SpecialAttribute;
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+State")]
            pub State = crate::System::Xml::XmlWellFormedWriter_State;
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+Token")]
            pub Token = crate::System::Xml::XmlWellFormedWriter_Token;
        }
        methods {
            inst fn AddAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceName: __il::Gc<__il::Il2CppString>);
            inst fn AddNamespace(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, kind: crate::System::Xml::XmlWellFormedWriter_NamespaceKind);
            inst fn AddToAttrHashTable(attributeIndex: i32);
            inst fn AddToNamespaceHashtable(namespaceIndex: i32);
            inst fn AdvanceState(token: crate::System::Xml::XmlWellFormedWriter_Token);
            inst fn CheckNCName(ncname: __il::Gc<__il::Il2CppString>);
            virtual(28) fn Close();
            static fn DupAttrException(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlException>;
            virtual(29) fn Flush();
            inst fn GeneratePrefix() -> __il::Gc<__il::Il2CppString>;
            static fn GetStateName(state: crate::System::Xml::XmlWellFormedWriter_State) -> __il::Gc<__il::Il2CppString>;
            static fn InvalidCharsException(name: __il::Gc<__il::Il2CppString>, badCharIndex: i32) -> __il::Gc<crate::System::Exception>;
            inst fn LookupLocalNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn LookupNamespaceIndex(prefix: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(30) fn LookupPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(writer: __il::Gc<crate::System::Xml::XmlWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            inst fn PopNamespaces(indexFrom: i32, indexTo: i32);
            inst fn PushNamespaceExplicit(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn PushNamespaceImplicit(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn SetSpecialAttribute(special: crate::System::Xml::XmlWellFormedWriter_SpecialAttribute);
            inst fn StartElementContent();
            inst fn StartFragment();
            inst fn ThrowInvalidStateTransition(token: crate::System::Xml::XmlWellFormedWriter_Token, currentState: crate::System::Xml::XmlWellFormedWriter_State);
            virtual(25) fn WriteBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(26) fn WriteBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(14) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            virtual(18) fn WriteCharEntity(ch: __il::Il2CppChar);
            virtual(22) fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            virtual(15) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            virtual(13) fn WriteEndAttribute();
            virtual(7) fn WriteEndDocument();
            virtual(10) fn WriteEndElement();
            virtual(17) fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            virtual(11) fn WriteFullEndElement();
            virtual(16) fn WriteProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            virtual(33) fn WriteQualifiedName(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(23) fn WriteRaw_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "WriteRaw";
            virtual(24) fn WriteRaw_Il2CppString1(data: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            virtual(12) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceName: __il::Gc<__il::Il2CppString>);
            inst fn WriteStartDocumentImpl(standalone: crate::System::Xml::XmlStandalone);
            virtual(5) fn WriteStartDocument_0() = "WriteStartDocument";
            virtual(6) fn WriteStartDocument__cordl_bool1(standalone: bool) = "WriteStartDocument";
            virtual(9) fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(20) fn WriteString(text: __il::Gc<__il::Il2CppString>);
            virtual(21) fn WriteSurrogateCharEntity(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar);
            virtual(37) fn WriteValue_DateTime1(value: crate::System::DateTime) = "WriteValue";
            virtual(40) fn WriteValue_Decimal4(value: crate::System::Decimal) = "WriteValue";
            virtual(34) fn WriteValue_Il2CppObject8(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(35) fn WriteValue_Il2CppString7(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            virtual(36) fn WriteValue__cordl_bool0(value: bool) = "WriteValue";
            virtual(39) fn WriteValue_f32_3(value: f32) = "WriteValue";
            virtual(38) fn WriteValue_f64_2(value: f64) = "WriteValue";
            virtual(41) fn WriteValue_i32_5(value: i32) = "WriteValue";
            virtual(42) fn WriteValue_i64_6(value: i64) = "WriteValue";
            virtual(19) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(writer: __il::Gc<crate::System::Xml::XmlWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
            inst fn get_InBase64() -> bool;
            inst fn get_IsClosedOrErrorState() -> bool;
            inst fn get_RawWriter() -> __il::Gc<crate::System::Xml::XmlRawWriter>;
            inst fn get_SaveAttrValue() -> bool;
            virtual(27) fn get_WriteState() -> crate::System::Xml::WriteState;
            virtual(32) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(31) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+AttrName")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/AttrName", feature = "System+Xml+XmlWellFormedWriter+AttrName")]
    struct XmlWellFormedWriter_AttrName {
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub namespaceUri: __il::Gc<__il::Il2CppString>,
            pub localName: __il::Gc<__il::Il2CppString>,
            pub prev: i32,
        }
        methods {
            inst fn IsDuplicate(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Set(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+AttributeValueCache")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/AttributeValueCache", feature = "System+Xml+XmlWellFormedWriter+AttributeValueCache")]
    class XmlWellFormedWriter_AttributeValueCache: __il::Il2CppObject {
        fields {
            pub stringValue: __il::Gc<crate::System::Text::StringBuilder>,
            pub singleStringValue: __il::Gc<__il::Il2CppString>,
            pub items: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlWellFormedWriter_AttributeValueCache_Item>>>,
            pub firstItem: i32,
            pub lastItem: i32,
        }
        types {
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+AttributeValueCache+BufferChunk")]
            pub BufferChunk = crate::System::Xml::XmlWellFormedWriter_AttributeValueCache_BufferChunk;
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+AttributeValueCache+Item")]
            pub Item = crate::System::Xml::XmlWellFormedWriter_AttributeValueCache_Item;
            #[cfg(feature = "System+Xml+XmlWellFormedWriter+AttributeValueCache+ItemType")]
            pub ItemType = crate::System::Xml::XmlWellFormedWriter_AttributeValueCache_ItemType;
        }
        methods {
            inst fn AddItem(_cordl_type: crate::System::Xml::XmlWellFormedWriter_AttributeValueCache_ItemType, data: __il::Gc<__il::Il2CppObject>);
            inst fn Clear();
            ctor fn New();
            inst fn Replay(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn StartComplexValue();
            inst fn Trim();
            inst fn WriteCharEntity(ch: __il::Il2CppChar);
            inst fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            inst fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            inst fn WriteRaw_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "WriteRaw";
            inst fn WriteRaw_Il2CppString1(data: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            inst fn WriteString(text: __il::Gc<__il::Il2CppString>);
            inst fn WriteSurrogateCharEntity(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar);
            inst fn WriteValue(value: __il::Gc<__il::Il2CppString>);
            inst fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn get_StringValue() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+AttributeValueCache+BufferChunk")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/AttributeValueCache/BufferChunk", feature = "System+Xml+XmlWellFormedWriter+AttributeValueCache+BufferChunk")]
    class XmlWellFormedWriter_AttributeValueCache_BufferChunk: __il::Il2CppObject {
        fields {
            pub buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub index: i32,
            pub count: i32,
        }
        methods {
            ctor fn New(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            inst fn _ctor(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+AttributeValueCache+Item")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/AttributeValueCache/Item", feature = "System+Xml+XmlWellFormedWriter+AttributeValueCache+Item")]
    class XmlWellFormedWriter_AttributeValueCache_Item: __il::Il2CppObject {
        fields {
            pub _cordl_type: crate::System::Xml::XmlWellFormedWriter_AttributeValueCache_ItemType,
            pub data: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New();
            inst fn Set(_cordl_type: crate::System::Xml::XmlWellFormedWriter_AttributeValueCache_ItemType, data: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+AttributeValueCache+ItemType")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/AttributeValueCache/ItemType")]
    enum XmlWellFormedWriter_AttributeValueCache_ItemType: i32 {
        CharEntity = 1i32,
        EntityRef = 0i32,
        Raw = 6i32,
        RawChars = 7i32,
        String = 4i32,
        StringChars = 5i32,
        SurrogateCharEntity = 2i32,
        ValueString = 8i32,
        Whitespace = 3i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+ElementScope")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/ElementScope", feature = "System+Xml+XmlWellFormedWriter+ElementScope")]
    struct XmlWellFormedWriter_ElementScope {
        fields {
            pub prevNSTop: i32,
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub localName: __il::Gc<__il::Il2CppString>,
            pub namespaceUri: __il::Gc<__il::Il2CppString>,
            pub xmlSpace: crate::System::Xml::XmlSpace,
            pub xmlLang: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Set(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, prevNSTop: i32);
            inst fn WriteEndElement(rawWriter: __il::Gc<crate::System::Xml::XmlRawWriter>);
            inst fn WriteFullEndElement(rawWriter: __il::Gc<crate::System::Xml::XmlRawWriter>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+Namespace")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/Namespace", feature = "System+Xml+XmlWellFormedWriter+Namespace")]
    struct XmlWellFormedWriter_Namespace {
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub namespaceUri: __il::Gc<__il::Il2CppString>,
            pub kind: crate::System::Xml::XmlWellFormedWriter_NamespaceKind,
            pub prevNsIndex: i32,
        }
        methods {
            inst fn Set(prefix: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, kind: crate::System::Xml::XmlWellFormedWriter_NamespaceKind);
            inst fn WriteDecl(writer: __il::Gc<crate::System::Xml::XmlWriter>, rawWriter: __il::Gc<crate::System::Xml::XmlRawWriter>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+NamespaceKind")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/NamespaceKind")]
    enum XmlWellFormedWriter_NamespaceKind: i32 {
        Implied = 2i32,
        NeedToWrite = 1i32,
        Special = 3i32,
        Written = 0i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+NamespaceResolverProxy")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/NamespaceResolverProxy", feature = "System+Xml+XmlWellFormedWriter+NamespaceResolverProxy")]
    class XmlWellFormedWriter_NamespaceResolverProxy: __il::Il2CppObject {
        implements {
            crate::System::Xml::IXmlNamespaceResolver,
        }
        fields {
            pub wfWriter: __il::Gc<crate::System::Xml::XmlWellFormedWriter>,
        }
        methods {
            ctor fn New(wfWriter: __il::Gc<crate::System::Xml::XmlWellFormedWriter>);
            inst fn System_Xml_IXmlNamespaceResolver_GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>> = "System.Xml.IXmlNamespaceResolver.GetNamespacesInScope";
            inst fn System_Xml_IXmlNamespaceResolver_LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupNamespace";
            inst fn System_Xml_IXmlNamespaceResolver_LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupPrefix";
            inst fn _ctor(wfWriter: __il::Gc<crate::System::Xml::XmlWellFormedWriter>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+SpecialAttribute")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/SpecialAttribute")]
    enum XmlWellFormedWriter_SpecialAttribute: i32 {
        DefaultXmlns = 1i32,
        No = 0i32,
        PrefixedXmlns = 2i32,
        XmlLang = 4i32,
        XmlSpace = 3i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+State")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/State")]
    enum XmlWellFormedWriter_State: i32 {
        AfterRootEle = 7i32,
        AfterRootLevelAttr = 14i32,
        Attribute = 8i32,
        B64Attribute = 6i32,
        B64Content = 5i32,
        Closed = 15i32,
        Content = 4i32,
        Document = 2i32,
        Element = 3i32,
        EndAttrEEle = 108i32,
        EndAttrSAttr = 111i32,
        EndAttrSCont = 109i32,
        EndAttrSEle = 107i32,
        EndDocument = 10i32,
        Error = 16i32,
        PostB64Attr = 113i32,
        PostB64Cont = 112i32,
        PostB64RootAttr = 114i32,
        RootLevelAttr = 11i32,
        RootLevelB64Attr = 13i32,
        RootLevelSpecAttr = 12i32,
        SpecialAttr = 9i32,
        Start = 0i32,
        StartContent = 101i32,
        StartContentB64 = 103i32,
        StartContentEle = 102i32,
        StartDoc = 104i32,
        StartDocEle = 106i32,
        StartFragB64 = 117i32,
        StartFragCont = 116i32,
        StartFragEle = 115i32,
        StartRootLevelAttr = 118i32,
        TopLevel = 1i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlWellFormedWriter+Token")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWellFormedWriter/Token")]
    enum XmlWellFormedWriter_Token: i32 {
        AtomicValue = 11i32,
        Base64 = 12i32,
        CData = 10i32,
        Comment = 3i32,
        Dtd = 4i32,
        EndAttribute = 8i32,
        EndDocument = 1i32,
        EndElement = 6i32,
        PI = 2i32,
        RawData = 13i32,
        StartAttribute = 7i32,
        StartDocument = 0i32,
        StartElement = 5i32,
        Text = 9i32,
        Whitespace = 14i32,
    }
}
