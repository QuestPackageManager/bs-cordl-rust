use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdValidator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdValidator", feature = "System+Xml+Schema+XsdValidator")]
    class XsdValidator: crate::System::Xml::Schema::BaseValidator, fields_at = 0x7c {
        fields {
            pub startIDConstraint: i32,
            pub validationStack: __il::Gc<crate::System::Xml::HWStack>,
            pub attPresence: __il::Gc<crate::System::Collections::Hashtable>,
            pub nsManager: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
            pub bManageNamespaces: bool,
            pub IDs: __il::Gc<crate::System::Collections::Hashtable>,
            pub idRefListHead: __il::Gc<crate::System::Xml::Schema::IdRefNode>,
            pub inlineSchemaParser: __il::Gc<crate::System::Xml::Schema::Parser>,
            pub processContents: crate::System::Xml::Schema::XmlSchemaContentProcessing,
            pub NsXmlNs: __il::Gc<__il::Il2CppString>,
            pub NsXs: __il::Gc<__il::Il2CppString>,
            pub NsXsi: __il::Gc<__il::Il2CppString>,
            pub XsiType: __il::Gc<__il::Il2CppString>,
            pub XsiNil: __il::Gc<__il::Il2CppString>,
            pub XsiSchemaLocation: __il::Gc<__il::Il2CppString>,
            pub XsiNoNamespaceSchemaLocation: __il::Gc<__il::Il2CppString>,
            pub XsdSchema: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddID(name: __il::Gc<__il::Il2CppString>, node: __il::Gc<__il::Il2CppObject>);
            inst fn AddIdentityConstraints();
            inst fn AttributeIdentityConstraints(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, obj: __il::Gc<__il::Il2CppObject>, sobj: __il::Gc<__il::Il2CppString>, attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>);
            inst fn CheckForwardRefs();
            inst fn CheckValue(value: __il::Gc<__il::Il2CppString>, attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>);
            virtual(6) fn CompleteValidation();
            inst fn ElementIdentityConstraints();
            inst fn EndElementIdentityConstraints();
            inst fn FastGetElementDecl(particle: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            virtual(7) fn FindId(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn Init();
            inst fn IsXSDRoot(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn LoadSchema(uri: __il::Gc<__il::Il2CppString>, url: __il::Gc<__il::Il2CppString>);
            inst fn LoadSchemaFromLocation(uri: __il::Gc<__il::Il2CppString>, url: __il::Gc<__il::Il2CppString>);
            ctor fn New_BaseValidator0(validator: __il::Gc<crate::System::Xml::Schema::BaseValidator>);
            ctor fn New_XmlValidatingReaderImpl_XmlSchemaCollection_IValidationEventHandling1(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>, schemaCollection: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>);
            inst fn Pop();
            inst fn ProcessElement(particle: __il::Gc<__il::Il2CppObject>);
            inst fn ProcessInlineSchema();
            inst fn ProcessTokenizedType(ttype: crate::System::Xml::XmlTokenizedType, name: __il::Gc<__il::Il2CppString>);
            inst fn ProcessXsiAttributes(xsiType: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlQualifiedName>>, xsiNil: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn Push(elementName: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn ThoroughGetElementDecl(elementDecl: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>, xsiType: __il::Gc<crate::System::Xml::XmlQualifiedName>, xsiNil: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            inst fn UnWrapUnion(typedValue: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn Validate();
            inst fn ValidateChildElement() -> __il::Gc<__il::Il2CppObject>;
            inst fn ValidateElement();
            inst fn ValidateEndElement();
            inst fn ValidateEndStartElement();
            inst fn ValidateStartElement();
            inst fn ValidateStartElementIdentityConstraints();
            inst fn _ctor_BaseValidator0(validator: __il::Gc<crate::System::Xml::Schema::BaseValidator>) = ".ctor";
            inst fn _ctor_XmlValidatingReaderImpl_XmlSchemaCollection_IValidationEventHandling1(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>, schemaCollection: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>) = ".ctor";
            inst fn get_HasIdentityConstraints() -> bool;
            inst fn get_HasSchema() -> bool;
            inst fn get_IsInlineSchemaStarted() -> bool;
            virtual(4) fn get_PreserveWhitespace() -> bool;
        }
    }
}
