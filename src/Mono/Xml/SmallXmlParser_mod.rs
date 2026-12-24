use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Xml+SmallXmlParser")]
cordl_type! {
    #[il2cpp("Mono.Xml", "SmallXmlParser", feature = "Mono+Xml+SmallXmlParser")]
    class SmallXmlParser: __il::Il2CppObject {
        fields {
            pub handler: __il::Gc<crate::Mono::Xml::SmallXmlParser_IContentHandler>,
            pub reader: __il::Gc<crate::System::IO::TextReader>,
            pub elementNames: __il::Gc<crate::System::Collections::Stack>,
            pub xmlSpaces: __il::Gc<crate::System::Collections::Stack>,
            pub xmlSpace: __il::Gc<__il::Il2CppString>,
            pub buffer: __il::Gc<crate::System::Text::StringBuilder>,
            pub nameBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub isWhitespace: bool,
            pub attributes: __il::Gc<crate::Mono::Xml::SmallXmlParser_AttrListImpl>,
            pub line: i32,
            pub column: i32,
            pub resetColumn: bool,
        }
        types {
            #[cfg(feature = "Mono+Xml+SmallXmlParser+AttrListImpl")]
            pub AttrListImpl = crate::Mono::Xml::SmallXmlParser_AttrListImpl;
            #[cfg(feature = "Mono+Xml+SmallXmlParser+IAttrList")]
            IAttrList = crate::Mono::Xml::SmallXmlParser_IAttrList;
            #[cfg(feature = "Mono+Xml+SmallXmlParser+IContentHandler")]
            IContentHandler = crate::Mono::Xml::SmallXmlParser_IContentHandler;
        }
        methods {
            inst fn Cleanup();
            inst fn Error(msg: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            inst fn Expect(c: i32);
            inst fn HandleBufferedContent();
            inst fn HandleWhitespaces();
            inst fn IsNameChar(c: __il::Il2CppChar, start: bool) -> bool;
            inst fn IsWhitespace(c: i32) -> bool;
            ctor fn New();
            inst fn Parse(input: __il::Gc<crate::System::IO::TextReader>, handler: __il::Gc<crate::Mono::Xml::SmallXmlParser_IContentHandler>);
            inst fn Peek() -> i32;
            inst fn Read() -> i32;
            inst fn ReadAttribute(a: __il::Gc<crate::Mono::Xml::SmallXmlParser_AttrListImpl>);
            inst fn ReadCDATASection();
            inst fn ReadCharacterReference() -> i32;
            inst fn ReadCharacters();
            inst fn ReadComment();
            inst fn ReadContent();
            inst fn ReadName() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadReference();
            inst fn ReadUntil(until: __il::Il2CppChar, handleReferences: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn SkipWhitespaces_0() = "SkipWhitespaces";
            inst fn SkipWhitespaces__cordl_bool1(expected: bool) = "SkipWhitespaces";
            inst fn UnexpectedEndError() -> __il::Gc<crate::System::Exception>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Xml+SmallXmlParser+AttrListImpl")]
cordl_type! {
    #[il2cpp("Mono.Xml", "SmallXmlParser/AttrListImpl", feature = "Mono+Xml+SmallXmlParser+AttrListImpl")]
    class SmallXmlParser_AttrListImpl: __il::Il2CppObject {
        implements {
            crate::Mono::Xml::SmallXmlParser_IAttrList,
        }
        fields {
            pub attrNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub attrValues: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn Add(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn Clear();
            inst fn GetName(i: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetValue_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetValue";
            inst fn GetValue_i32_0(i: i32) -> __il::Gc<__il::Il2CppString> = "GetValue";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Length() -> i32;
            inst fn get_Names() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_Values() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Xml+SmallXmlParser+IAttrList")]
cordl_type! {
    #[il2cpp("Mono.Xml", "SmallXmlParser/IAttrList", feature = "Mono+Xml+SmallXmlParser+IAttrList")]
    interface SmallXmlParser_IAttrList, contract = SmallXmlParser_IAttrList_Methods {
        methods {
            virtual(1) fn GetName(i: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn GetValue_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetValue";
            virtual(2) fn GetValue_i32_0(i: i32) -> __il::Gc<__il::Il2CppString> = "GetValue";
            virtual(0) fn get_Length() -> i32;
            virtual(4) fn get_Names() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(5) fn get_Values() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Xml+SmallXmlParser+IContentHandler")]
cordl_type! {
    #[il2cpp("Mono.Xml", "SmallXmlParser/IContentHandler", feature = "Mono+Xml+SmallXmlParser+IContentHandler")]
    interface SmallXmlParser_IContentHandler, contract = SmallXmlParser_IContentHandler_Methods {
        methods {
            virtual(5) fn OnChars(text: __il::Gc<__il::Il2CppString>);
            virtual(3) fn OnEndElement(name: __il::Gc<__il::Il2CppString>);
            virtual(1) fn OnEndParsing(parser: __il::Gc<crate::Mono::Xml::SmallXmlParser>);
            virtual(6) fn OnIgnorableWhitespace(text: __il::Gc<__il::Il2CppString>);
            virtual(4) fn OnProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            virtual(2) fn OnStartElement(name: __il::Gc<__il::Il2CppString>, attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>);
            virtual(0) fn OnStartParsing(parser: __il::Gc<crate::Mono::Xml::SmallXmlParser>);
        }
    }
}
