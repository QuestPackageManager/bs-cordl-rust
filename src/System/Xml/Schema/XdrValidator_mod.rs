use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrValidator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrValidator", feature = "System+Xml+Schema+XdrValidator")]
    class XdrValidator: crate::System::Xml::Schema::BaseValidator {
        fields {
            pub validationStack: __il::Gc<crate::System::Xml::HWStack>,
            pub attPresence: __il::Gc<crate::System::Collections::Hashtable>,
            pub name: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub nsManager: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
            pub isProcessContents: bool,
            pub IDs: __il::Gc<crate::System::Collections::Hashtable>,
            pub idRefListHead: __il::Gc<crate::System::Xml::Schema::IdRefNode>,
            pub inlineSchemaParser: __il::Gc<crate::System::Xml::Schema::Parser>,
        }
        methods {
            inst fn AddID(name: __il::Gc<__il::Il2CppString>, node: __il::Gc<__il::Il2CppObject>);
            static fn CheckDefaultValue(value: __il::Gc<__il::Il2CppString>, attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>, sinfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>, nsManager: __il::Gc<crate::System::Xml::XmlNamespaceManager>, NameTable: __il::Gc<crate::System::Xml::XmlNameTable>, sender: __il::Gc<__il::Il2CppObject>, eventhandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, baseUri: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32);
            inst fn CheckForwardRefs();
            inst fn CheckValue(value: __il::Gc<__il::Il2CppString>, attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>);
            virtual(6) fn CompleteValidation();
            virtual(7) fn FindId(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn Init();
            inst fn LoadSchema(uri: __il::Gc<__il::Il2CppString>);
            inst fn LoadSchemaFromLocation(uri: __il::Gc<__il::Il2CppString>);
            ctor fn New_BaseValidator0(validator: __il::Gc<crate::System::Xml::Schema::BaseValidator>);
            ctor fn New_XmlValidatingReaderImpl_XmlSchemaCollection_IValidationEventHandling1(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>, schemaCollection: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>);
            inst fn Pop();
            inst fn ProcessElement();
            inst fn ProcessInlineSchema();
            inst fn ProcessTokenizedType(ttype: crate::System::Xml::XmlTokenizedType, name: __il::Gc<__il::Il2CppString>);
            inst fn Push(elementName: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn QualifiedName(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn ThoroughGetElementDecl() -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            virtual(5) fn Validate();
            inst fn ValidateChildElement();
            inst fn ValidateElement();
            inst fn ValidateEndElement();
            inst fn ValidateEndStartElement();
            inst fn ValidateStartElement();
            inst fn _ctor_BaseValidator0(validator: __il::Gc<crate::System::Xml::Schema::BaseValidator>) = ".ctor";
            inst fn _ctor_XmlValidatingReaderImpl_XmlSchemaCollection_IValidationEventHandling1(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>, schemaCollection: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>) = ".ctor";
            inst fn get_HasSchema() -> bool;
            inst fn get_IsInlineSchemaStarted() -> bool;
            virtual(4) fn get_PreserveWhitespace() -> bool;
        }
    }
}
