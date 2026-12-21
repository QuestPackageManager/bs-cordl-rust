use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaNamespaceManager")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaNamespaceManager", feature = "System+Xml+Schema+SchemaNamespaceManager")]
    class SchemaNamespaceManager: crate::System::Xml::XmlNamespaceManager {
        fields {
            pub node: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>,
        }
        methods {
            virtual(16) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn LookupPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn _ctor(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = ".ctor";
        }
    }
}
