use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+BaseValidator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "BaseValidator", feature = "System+Xml+Schema+BaseValidator")]
    class BaseValidator: __il::Il2CppObject {
        fields {
            pub schemaCollection: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>,
            pub eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>,
            pub positionInfo: __il::Gc<crate::System::Xml::PositionInfo>,
            pub xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>,
            pub baseUri: __il::Gc<crate::System::Uri>,
            pub schemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>,
            pub reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>,
            pub elementName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub context: __il::Gc<crate::System::Xml::Schema::ValidationState>,
            pub textValue: __il::Gc<crate::System::Text::StringBuilder>,
            pub textString: __il::Gc<__il::Il2CppString>,
            pub hasSibling: bool,
            pub checkDatatype: bool,
        }
        methods {
            virtual(6) fn CompleteValidation();
            static fn CreateInstance(valType: crate::System::Xml::ValidationType, reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>, schemaCollection: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>, processIdentityConstraints: bool) -> __il::Gc<crate::System::Xml::Schema::BaseValidator>;
            virtual(7) fn FindId(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_BaseValidator0(other: __il::Gc<crate::System::Xml::Schema::BaseValidator>);
            ctor fn New_XmlValidatingReaderImpl_XmlSchemaCollection_IValidationEventHandling1(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>, schemaCollection: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>);
            static fn ProcessEntity_IValidationEventHandling_Il2CppString_i32_1(sinfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>, name: __il::Gc<__il::Il2CppString>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>, baseUriStr: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32) = "ProcessEntity";
            static fn ProcessEntity_Il2CppObject_ValidationEventHandler_Il2CppString_i32_0(sinfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>, name: __il::Gc<__il::Il2CppString>, sender: __il::Gc<__il::Il2CppObject>, eventhandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, baseUri: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32) = "ProcessEntity";
            inst fn SaveTextValue(value: __il::Gc<__il::Il2CppString>);
            inst fn SendValidationEvent_Il2CppString0(code: __il::Gc<__il::Il2CppString>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppArray1(code: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppArray_XmlSeverityType5(code: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString2(code: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString_XmlSeverityType4(code: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSchemaException3(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSchemaException_XmlSeverityType6(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            virtual(5) fn Validate();
            inst fn ValidateText();
            inst fn ValidateWhitespace();
            inst fn _ctor_BaseValidator0(other: __il::Gc<crate::System::Xml::Schema::BaseValidator>) = ".ctor";
            inst fn _ctor_XmlValidatingReaderImpl_XmlSchemaCollection_IValidationEventHandling1(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>, schemaCollection: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>) = ".ctor";
            inst fn get_BaseUri() -> __il::Gc<crate::System::Uri>;
            inst fn get_EventHandler() -> __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>;
            inst fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            inst fn get_PositionInfo() -> __il::Gc<crate::System::Xml::PositionInfo>;
            virtual(4) fn get_PreserveWhitespace() -> bool;
            inst fn get_Reader() -> __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>;
            inst fn get_SchemaCollection() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>;
            inst fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::SchemaInfo>;
            inst fn get_SchemaNames() -> __il::Gc<crate::System::Xml::Schema::SchemaNames>;
            inst fn get_XmlResolver() -> __il::Gc<crate::System::Xml::XmlResolver>;
            inst fn set_BaseUri(value: __il::Gc<crate::System::Uri>);
            inst fn set_DtdInfo(value: __il::Gc<crate::System::Xml::IDtdInfo>);
            inst fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
        }
    }
}
