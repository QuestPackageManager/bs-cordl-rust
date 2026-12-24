use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlTextWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextWriter", feature = "System+Xml+XmlTextWriter")]
    class XmlTextWriter: crate::System::Xml::XmlWriter {
        fields {
            pub textWriter: __il::Gc<crate::System::IO::TextWriter>,
            pub xmlEncoder: __il::Gc<crate::System::Xml::XmlTextEncoder>,
            pub encoding: __il::Gc<crate::System::Text::Encoding>,
            pub formatting: crate::System::Xml::Formatting,
            pub indented: bool,
            pub indentation: i32,
            pub indentChar: __il::Il2CppChar,
            pub stack: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlTextWriter_TagInfo>>,
            pub top: i32,
            pub stateTable: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlTextWriter_State>>,
            pub currentState: crate::System::Xml::XmlTextWriter_State,
            pub lastToken: crate::System::Xml::XmlTextWriter_Token,
            pub base64Encoder: __il::Gc<crate::System::Xml::XmlTextWriterBase64Encoder>,
            pub quoteChar: __il::Il2CppChar,
            pub curQuoteChar: __il::Il2CppChar,
            pub namespaces: bool,
            pub specialAttr: crate::System::Xml::XmlTextWriter_SpecialAttr,
            pub prefixForXmlNs: __il::Gc<__il::Il2CppString>,
            pub flush: bool,
            pub nsStack: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlTextWriter_Namespace>>,
            pub nsTop: i32,
            pub nsHashtable: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
            pub useNsHashtable: bool,
            pub xmlCharType: crate::System::Xml::XmlCharType,
        }
        types {
            #[cfg(feature = "System+Xml+XmlTextWriter+Namespace")]
            pub Namespace = crate::System::Xml::XmlTextWriter_Namespace;
            #[cfg(feature = "System+Xml+XmlTextWriter+NamespaceState")]
            pub NamespaceState = crate::System::Xml::XmlTextWriter_NamespaceState;
            #[cfg(feature = "System+Xml+XmlTextWriter+SpecialAttr")]
            pub SpecialAttr = crate::System::Xml::XmlTextWriter_SpecialAttr;
            #[cfg(feature = "System+Xml+XmlTextWriter+State")]
            pub State = crate::System::Xml::XmlTextWriter_State;
            #[cfg(feature = "System+Xml+XmlTextWriter+TagInfo")]
            pub TagInfo = crate::System::Xml::XmlTextWriter_TagInfo;
            #[cfg(feature = "System+Xml+XmlTextWriter+Token")]
            pub Token = crate::System::Xml::XmlTextWriter_Token;
        }
        methods {
            inst fn AddNamespace(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, declared: bool);
            inst fn AddToNamespaceHashtable(namespaceIndex: i32);
            inst fn AutoComplete(token: crate::System::Xml::XmlTextWriter_Token);
            inst fn AutoCompleteAll();
            virtual(28) fn Close();
            inst fn FindPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(29) fn Flush();
            inst fn FlushEncoders();
            inst fn GeneratePrefix() -> __il::Gc<__il::Il2CppString>;
            inst fn HandleSpecialAttribute();
            inst fn Indent(beforeEndElement: bool);
            inst fn InternalWriteEndElement(longFormat: bool);
            inst fn InternalWriteName(name: __il::Gc<__il::Il2CppString>, isNCName: bool);
            inst fn InternalWriteProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            inst fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn LookupNamespaceInCurrentScope(prefix: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(30) fn LookupPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_Il2CppString_Encoding2(filename: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_Stream_Encoding1(w: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_TextWriter3(w: __il::Gc<crate::System::IO::TextWriter>);
            inst fn PopNamespaces(indexFrom: i32, indexTo: i32);
            inst fn PushNamespace(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, declared: bool);
            inst fn PushStack();
            inst fn StartDocument(standalone: i32);
            inst fn ValidateName(name: __il::Gc<__il::Il2CppString>, isNCName: bool);
            inst fn VerifyPrefixXml(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(25) fn WriteBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(26) fn WriteBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(14) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            virtual(18) fn WriteCharEntity(ch: __il::Il2CppChar);
            virtual(22) fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            virtual(15) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            virtual(13) fn WriteEndAttribute();
            inst fn WriteEndAttributeQuote();
            virtual(7) fn WriteEndDocument();
            virtual(10) fn WriteEndElement();
            inst fn WriteEndStartTag(empty: bool);
            virtual(17) fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            virtual(11) fn WriteFullEndElement();
            virtual(16) fn WriteProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            virtual(33) fn WriteQualifiedName(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(23) fn WriteRaw_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "WriteRaw";
            virtual(24) fn WriteRaw_Il2CppString1(data: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            virtual(12) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(5) fn WriteStartDocument_0() = "WriteStartDocument";
            virtual(6) fn WriteStartDocument__cordl_bool1(standalone: bool) = "WriteStartDocument";
            virtual(9) fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(20) fn WriteString(text: __il::Gc<__il::Il2CppString>);
            virtual(21) fn WriteSurrogateCharEntity(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar);
            virtual(19) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Encoding2(filename: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_Stream_Encoding1(w: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_TextWriter3(w: __il::Gc<crate::System::IO::TextWriter>) = ".ctor";
            inst fn get_BaseStream() -> __il::Gc<crate::System::IO::Stream>;
            virtual(27) fn get_WriteState() -> crate::System::Xml::WriteState;
            virtual(32) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(31) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
            inst fn set_Formatting(value: crate::System::Xml::Formatting);
            inst fn set_Namespaces(value: bool);
            inst fn set_QuoteChar(value: __il::Il2CppChar);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextWriter+Namespace")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextWriter/Namespace", feature = "System+Xml+XmlTextWriter+Namespace")]
    struct XmlTextWriter_Namespace {
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub declared: bool,
            pub prevNsIndex: i32,
        }
        methods {
            inst fn Set(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, declared: bool);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextWriter+NamespaceState")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextWriter/NamespaceState")]
    enum XmlTextWriter_NamespaceState: i32 {
        DeclaredAndWrittenOut = 3i32,
        DeclaredButNotWrittenOut = 2i32,
        NotDeclaredButInScope = 1i32,
        Uninitialized = 0i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextWriter+SpecialAttr")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextWriter/SpecialAttr")]
    enum XmlTextWriter_SpecialAttr: i32 {
        None = 0i32,
        XmlLang = 2i32,
        XmlNs = 3i32,
        XmlSpace = 1i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextWriter+State")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextWriter/State")]
    enum XmlTextWriter_State: i32 {
        AttrOnly = 6i32,
        Attribute = 4i32,
        Closed = 9i32,
        Content = 5i32,
        Element = 3i32,
        Epilog = 7i32,
        Error = 8i32,
        PostDTD = 2i32,
        Prolog = 1i32,
        Start = 0i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextWriter+TagInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextWriter/TagInfo", feature = "System+Xml+XmlTextWriter+TagInfo")]
    struct XmlTextWriter_TagInfo {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub defaultNs: __il::Gc<__il::Il2CppString>,
            pub defaultNsState: crate::System::Xml::XmlTextWriter_NamespaceState,
            pub xmlSpace: crate::System::Xml::XmlSpace,
            pub xmlLang: __il::Gc<__il::Il2CppString>,
            pub prevNsTop: i32,
            pub prefixCount: i32,
            pub mixed: bool,
        }
        methods {
            inst fn Init(nsTop: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlTextWriter+Token")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextWriter/Token")]
    enum XmlTextWriter_Token: i32 {
        Base64 = 10i32,
        CData = 3i32,
        Comment = 2i32,
        Content = 9i32,
        Doctype = 1i32,
        Empty = 13i32,
        EndAttribute = 8i32,
        EndElement = 5i32,
        LongEndElement = 6i32,
        PI = 0i32,
        RawData = 11i32,
        StartAttribute = 7i32,
        StartElement = 4i32,
        Whitespace = 12i32,
    }
}
