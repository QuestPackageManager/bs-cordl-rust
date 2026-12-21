use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+DtdValidator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "DtdValidator", feature = "System+Xml+Schema+DtdValidator")]
    class DtdValidator: crate::System::Xml::Schema::BaseValidator {
        fields {
            pub validationStack: __il::Gc<crate::System::Xml::HWStack>,
            pub attPresence: __il::Gc<crate::System::Collections::Hashtable>,
            pub name: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub IDs: __il::Gc<crate::System::Collections::Hashtable>,
            pub idRefListHead: __il::Gc<crate::System::Xml::Schema::IdRefNode>,
            pub processIdentityConstraints: bool,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+DtdValidator+NamespaceManager")]
            pub NamespaceManager = crate::System::Xml::Schema::DtdValidator_NamespaceManager;
        }
        methods {
            inst fn AddID(name: __il::Gc<__il::Il2CppString>, node: __il::Gc<__il::Il2CppObject>);
            static fn CheckDefaultValue(attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>, sinfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>, baseUriStr: __il::Gc<__il::Il2CppString>);
            inst fn CheckForwardRefs();
            inst fn CheckValue(value: __il::Gc<__il::Il2CppString>, attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>);
            virtual(6) fn CompleteValidation();
            virtual(7) fn FindId(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GenEntity(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            inst fn GetEntity(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>, fParameterEntity: bool) -> __il::Gc<crate::System::Xml::Schema::SchemaEntity>;
            inst fn Init();
            inst fn MeetsStandAloneConstraint() -> bool;
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>, processIdentityConstraints: bool);
            inst fn Pop() -> bool;
            inst fn ProcessElement();
            inst fn ProcessTokenizedType(ttype: crate::System::Xml::XmlTokenizedType, name: __il::Gc<__il::Il2CppString>);
            inst fn Push(elementName: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            static fn SetDefaultTypedValue(attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>, readerAdapter: __il::Gc<crate::System::Xml::IDtdParserAdapter>);
            virtual(5) fn Validate();
            inst fn ValidateChildElement();
            inst fn ValidateElement();
            inst fn ValidateEndElement();
            inst fn ValidateEndStartElement();
            inst fn ValidatePIComment();
            inst fn ValidateStartElement();
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>, processIdentityConstraints: bool) = ".ctor";
            virtual(4) fn get_PreserveWhitespace() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+DtdValidator+NamespaceManager")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "DtdValidator/NamespaceManager", feature = "System+Xml+Schema+DtdValidator+NamespaceManager")]
    class DtdValidator_NamespaceManager: crate::System::Xml::XmlNamespaceManager {
        methods {
            virtual(16) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
