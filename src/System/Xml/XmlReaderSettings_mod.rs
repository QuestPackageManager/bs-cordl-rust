use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlReaderSettings")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlReaderSettings", feature = "System+Xml+XmlReaderSettings")]
    class XmlReaderSettings: __il::Il2CppObject {
        fields {
            pub useAsync: bool,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>,
            pub lineNumberOffset: i32,
            pub linePositionOffset: i32,
            pub conformanceLevel: crate::System::Xml::ConformanceLevel,
            pub checkCharacters: bool,
            pub maxCharactersInDocument: i64,
            pub maxCharactersFromEntities: i64,
            pub ignoreWhitespace: bool,
            pub ignorePIs: bool,
            pub ignoreComments: bool,
            pub dtdProcessing: crate::System::Xml::DtdProcessing,
            pub validationType: crate::System::Xml::ValidationType,
            pub validationFlags: crate::System::Xml::Schema::XmlSchemaValidationFlags,
            pub schemas: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>,
            pub valEventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>,
            pub closeInput: bool,
            pub isReadOnly: bool,
            pub _IsXmlResolverSet_k__BackingField: bool,
        }
        methods {
            inst fn AddValidation(reader: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<crate::System::Xml::XmlReader>;
            inst fn CheckReadOnly(propertyName: __il::Gc<__il::Il2CppString>);
            inst fn Clone() -> __il::Gc<crate::System::Xml::XmlReaderSettings>;
            static fn CreateDefaultResolver() -> __il::Gc<crate::System::Xml::XmlResolver>;
            inst fn CreateDtdValidatingReader(baseReader: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>;
            inst fn CreateReader_Stream_Uri_Il2CppString_XmlParserContext0(input: __il::Gc<crate::System::IO::Stream>, baseUri: __il::Gc<crate::System::Uri>, baseUriString: __il::Gc<__il::Il2CppString>, inputContext: __il::Gc<crate::System::Xml::XmlParserContext>) -> __il::Gc<crate::System::Xml::XmlReader> = "CreateReader";
            inst fn CreateReader_TextReader_Il2CppString_XmlParserContext1(input: __il::Gc<crate::System::IO::TextReader>, baseUriString: __il::Gc<__il::Il2CppString>, inputContext: __il::Gc<crate::System::Xml::XmlParserContext>) -> __il::Gc<crate::System::Xml::XmlReader> = "CreateReader";
            static fn EnableLegacyXmlSettings() -> bool;
            inst fn GetEventHandler() -> __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>;
            inst fn GetXmlResolver() -> __il::Gc<crate::System::Xml::XmlResolver>;
            inst fn GetXmlResolver_CheckConfig() -> __il::Gc<crate::System::Xml::XmlResolver>;
            inst fn Initialize_0() = "Initialize";
            inst fn Initialize_XmlResolver1(resolver: __il::Gc<crate::System::Xml::XmlResolver>) = "Initialize";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Async() -> bool;
            inst fn get_CheckCharacters() -> bool;
            inst fn get_CloseInput() -> bool;
            inst fn get_ConformanceLevel() -> crate::System::Xml::ConformanceLevel;
            inst fn get_DtdProcessing() -> crate::System::Xml::DtdProcessing;
            inst fn get_IgnoreComments() -> bool;
            inst fn get_IgnoreProcessingInstructions() -> bool;
            inst fn get_IgnoreWhitespace() -> bool;
            inst fn get_IsXmlResolverSet() -> bool;
            inst fn get_LineNumberOffset() -> i32;
            inst fn get_LinePositionOffset() -> i32;
            inst fn get_MaxCharactersFromEntities() -> i64;
            inst fn get_MaxCharactersInDocument() -> i64;
            inst fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            inst fn get_Schemas() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>;
            inst fn get_ValidationFlags() -> crate::System::Xml::Schema::XmlSchemaValidationFlags;
            inst fn get_ValidationType() -> crate::System::Xml::ValidationType;
            inst fn set_Async(value: bool);
            inst fn set_CheckCharacters(value: bool);
            inst fn set_CloseInput(value: bool);
            inst fn set_ConformanceLevel(value: crate::System::Xml::ConformanceLevel);
            inst fn set_DtdProcessing(value: crate::System::Xml::DtdProcessing);
            inst fn set_IgnoreComments(value: bool);
            inst fn set_IgnoreProcessingInstructions(value: bool);
            inst fn set_IgnoreWhitespace(value: bool);
            inst fn set_IsXmlResolverSet(value: bool);
            inst fn set_LineNumberOffset(value: i32);
            inst fn set_LinePositionOffset(value: i32);
            inst fn set_MaxCharactersFromEntities(value: i64);
            inst fn set_MaxCharactersInDocument(value: i64);
            inst fn set_NameTable(value: __il::Gc<crate::System::Xml::XmlNameTable>);
            inst fn set_ReadOnly(value: bool);
            inst fn set_Schemas(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>);
            inst fn set_ValidationFlags(value: crate::System::Xml::Schema::XmlSchemaValidationFlags);
            inst fn set_ValidationType(value: crate::System::Xml::ValidationType);
            inst fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
        }
    }
}
