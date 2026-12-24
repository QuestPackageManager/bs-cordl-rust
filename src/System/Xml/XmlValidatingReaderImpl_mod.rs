use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlValidatingReaderImpl")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlValidatingReaderImpl", feature = "System+Xml+XmlValidatingReaderImpl")]
    class XmlValidatingReaderImpl: crate::System::Xml::XmlReader {
        implements {
            crate::System::Xml::IXmlLineInfo,
            crate::System::Xml::IXmlNamespaceResolver,
        }
        fields {
            pub coreReader: __il::Gc<crate::System::Xml::XmlReader>,
            pub coreReaderImpl: __il::Gc<crate::System::Xml::XmlTextReaderImpl>,
            pub coreReaderNSResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>,
            pub validationType: crate::System::Xml::ValidationType,
            pub validator: __il::Gc<crate::System::Xml::Schema::BaseValidator>,
            pub schemaCollection: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>,
            pub processIdentityConstraints: bool,
            pub parsingFunction: crate::System::Xml::XmlValidatingReaderImpl_ParsingFunction,
            pub eventHandling: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl_ValidationEventHandling>,
            pub parserContext: __il::Gc<crate::System::Xml::XmlParserContext>,
            pub readBinaryHelper: __il::Gc<crate::System::Xml::ReadContentAsBinaryHelper>,
            pub outerReader: __il::Gc<crate::System::Xml::XmlReader>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlValidatingReaderImpl+ParsingFunction")]
            pub ParsingFunction = crate::System::Xml::XmlValidatingReaderImpl_ParsingFunction;
            #[cfg(feature = "System+Xml+XmlValidatingReaderImpl+ValidationEventHandling")]
            pub ValidationEventHandling = crate::System::Xml::XmlValidatingReaderImpl_ValidationEventHandling;
        }
        methods {
            inst fn AddDefaultAttribute(attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>) -> bool;
            virtual(52) fn Close();
            virtual(40) fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_2(i: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn GetResolver() -> __il::Gc<crate::System::Xml::XmlResolver>;
            inst fn HasLineInfo() -> bool;
            virtual(56) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn MoveOffEntityReference();
            virtual(43) fn MoveToAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_2(i: i32) = "MoveToAttribute";
            virtual(48) fn MoveToElement() -> bool;
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlReader>, settingsEventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, processIdentityConstraints: bool);
            inst fn ParseDtdFromParserContext();
            inst fn ProcessCoreReaderEvent();
            virtual(50) fn Read() -> bool;
            virtual(49) fn ReadAttributeValue() -> bool;
            virtual(60) fn ReadContentAsBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(61) fn ReadContentAsBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(64) fn ReadString() -> __il::Gc<__il::Il2CppString>;
            virtual(58) fn ResolveEntity();
            inst fn ResolveEntityInternally();
            inst fn SetupValidation(valType: crate::System::Xml::ValidationType);
            inst fn System_Xml_IXmlNamespaceResolver_GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>> = "System.Xml.IXmlNamespaceResolver.GetNamespacesInScope";
            inst fn System_Xml_IXmlNamespaceResolver_LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupNamespace";
            inst fn System_Xml_IXmlNamespaceResolver_LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupPrefix";
            inst fn ValidateDefaultAttributeOnUse(defaultAttribute: __il::Gc<crate::System::Xml::IDtdDefaultAttributeInfo>, coreReader: __il::Gc<crate::System::Xml::XmlTextReaderImpl>);
            inst fn ValidateDtd();
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlReader>, settingsEventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, processIdentityConstraints: bool) = ".ctor";
            virtual(39) fn get_AttributeCount() -> i32;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(59) fn get_CanReadBinaryContent() -> bool;
            virtual(57) fn get_CanResolveEntity() -> bool;
            virtual(12) fn get_Depth() -> i32;
            virtual(75) fn get_DtdInfo() -> __il::Gc<crate::System::Xml::IDtdInfo>;
            virtual(51) fn get_EOF() -> bool;
            virtual(15) fn get_IsDefault() -> bool;
            virtual(14) fn get_IsEmptyElement() -> bool;
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            virtual(8) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(55) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(74) fn get_NamespaceManager() -> __il::Gc<crate::System::Xml::XmlNamespaceManager>;
            virtual(9) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespaces() -> bool;
            virtual(6) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(10) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn get_QuoteChar() -> __il::Il2CppChar;
            virtual(53) fn get_ReadState() -> crate::System::Xml::ReadState;
            inst fn get_Schemas() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>;
            virtual(5) fn get_Settings() -> __il::Gc<crate::System::Xml::XmlReaderSettings>;
            inst fn get_StandAlone() -> bool;
            inst fn get_TypedValueObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_ValidationType() -> crate::System::Xml::ValidationType;
            inst fn get_Validator() -> __il::Gc<crate::System::Xml::Schema::BaseValidator>;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
            inst fn set_SchemaTypeObject(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_TypedValueObject(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_Validator(value: __il::Gc<crate::System::Xml::Schema::BaseValidator>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlValidatingReaderImpl+ParsingFunction")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlValidatingReaderImpl/ParsingFunction")]
    enum XmlValidatingReaderImpl_ParsingFunction: i32 {
        Error = 6i32,
        InReadBinaryContent = 4i32,
        Init = 1i32,
        None = 7i32,
        ParseDtdFromContext = 2i32,
        Read = 0i32,
        ReaderClosed = 5i32,
        ResolveEntityInternally = 3i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlValidatingReaderImpl+ValidationEventHandling")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlValidatingReaderImpl/ValidationEventHandling", feature = "System+Xml+XmlValidatingReaderImpl+ValidationEventHandling")]
    class XmlValidatingReaderImpl_ValidationEventHandling: __il::Il2CppObject {
        implements {
            crate::System::Xml::IValidationEventHandling,
        }
        fields {
            pub reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>,
            pub eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>,
        }
        methods {
            inst fn AddHandler(handler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>);
            inst fn System_Xml_IValidationEventHandling_SendEvent(exception: __il::Gc<crate::System::Exception>, severity: crate::System::Xml::Schema::XmlSeverityType) = "System.Xml.IValidationEventHandling.SendEvent";
            inst fn System_Xml_IValidationEventHandling_get_EventHandler() -> __il::Gc<__il::Il2CppObject> = "System.Xml.IValidationEventHandling.get_EventHandler";
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>) = ".ctor";
        }
    }
}
