use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlWriterSettings")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWriterSettings", feature = "System+Xml+XmlWriterSettings")]
    class XmlWriterSettings: __il::Il2CppObject {
        fields {
            pub useAsync: bool,
            pub encoding: __il::Gc<crate::System::Text::Encoding>,
            pub omitXmlDecl: bool,
            pub newLineHandling: crate::System::Xml::NewLineHandling,
            pub newLineChars: __il::Gc<__il::Il2CppString>,
            pub indent: crate::System::Xml::TriState,
            pub indentChars: __il::Gc<__il::Il2CppString>,
            pub newLineOnAttributes: bool,
            pub closeOutput: bool,
            pub namespaceHandling: crate::System::Xml::NamespaceHandling,
            pub conformanceLevel: crate::System::Xml::ConformanceLevel,
            pub checkCharacters: bool,
            pub writeEndDocumentOnClose: bool,
            pub outputMethod: crate::System::Xml::XmlOutputMethod,
            pub cdataSections: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Xml::XmlQualifiedName>>>,
            pub doNotEscapeUriAttributes: bool,
            pub mergeCDataSections: bool,
            pub mediaType: __il::Gc<__il::Il2CppString>,
            pub docTypeSystem: __il::Gc<__il::Il2CppString>,
            pub docTypePublic: __il::Gc<__il::Il2CppString>,
            pub standalone: crate::System::Xml::XmlStandalone,
            pub autoXmlDecl: bool,
            pub isReadOnly: bool,
        }
        methods {
            inst fn CheckReadOnly(propertyName: __il::Gc<__il::Il2CppString>);
            inst fn Clone() -> __il::Gc<crate::System::Xml::XmlWriterSettings>;
            inst fn CreateWriter_Stream0(output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::Xml::XmlWriter> = "CreateWriter";
            inst fn CreateWriter_TextWriter1(output: __il::Gc<crate::System::IO::TextWriter>) -> __il::Gc<crate::System::Xml::XmlWriter> = "CreateWriter";
            inst fn Initialize();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Async() -> bool;
            inst fn get_AutoXmlDeclaration() -> bool;
            inst fn get_CDataSectionElements() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Xml::XmlQualifiedName>>>;
            inst fn get_CheckCharacters() -> bool;
            inst fn get_CloseOutput() -> bool;
            inst fn get_ConformanceLevel() -> crate::System::Xml::ConformanceLevel;
            inst fn get_DoNotEscapeUriAttributes() -> bool;
            inst fn get_DocTypePublic() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DocTypeSystem() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Encoding() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn get_Indent() -> bool;
            inst fn get_IndentChars() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IndentInternal() -> crate::System::Xml::TriState;
            inst fn get_IsQuerySpecific() -> bool;
            inst fn get_MediaType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MergeCDataSections() -> bool;
            inst fn get_NamespaceHandling() -> crate::System::Xml::NamespaceHandling;
            inst fn get_NewLineChars() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NewLineHandling() -> crate::System::Xml::NewLineHandling;
            inst fn get_NewLineOnAttributes() -> bool;
            inst fn get_OmitXmlDeclaration() -> bool;
            inst fn get_OutputMethod() -> crate::System::Xml::XmlOutputMethod;
            inst fn get_Standalone() -> crate::System::Xml::XmlStandalone;
            inst fn get_WriteEndDocumentOnClose() -> bool;
            inst fn set_ConformanceLevel(value: crate::System::Xml::ConformanceLevel);
            inst fn set_Indent(value: bool);
            inst fn set_NamespaceHandling(value: crate::System::Xml::NamespaceHandling);
            inst fn set_OmitXmlDeclaration(value: bool);
            inst fn set_OutputMethod(value: crate::System::Xml::XmlOutputMethod);
            inst fn set_ReadOnly(value: bool);
        }
    }
}
