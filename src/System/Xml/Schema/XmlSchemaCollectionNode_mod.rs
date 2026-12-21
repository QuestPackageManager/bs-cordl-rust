use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaCollectionNode")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaCollectionNode", feature = "System+Xml+Schema+XmlSchemaCollectionNode")]
    class XmlSchemaCollectionNode: __il::Il2CppObject {
        fields {
            pub namespaceUri: __il::Gc<__il::Il2CppString>,
            pub schemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>,
            pub schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Schema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::SchemaInfo>;
            inst fn set_NamespaceURI(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Schema(value: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn set_SchemaInfo(value: __il::Gc<crate::System::Xml::Schema::SchemaInfo>);
        }
    }
}
