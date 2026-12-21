use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Parser")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Parser", feature = "System+Xml+Schema+Parser")]
    class Parser: __il::Il2CppObject {
        fields {
            pub schemaType: crate::System::Xml::Schema::SchemaType,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>,
            pub eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>,
            pub namespaceManager: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
            pub reader: __il::Gc<crate::System::Xml::XmlReader>,
            pub positionInfo: __il::Gc<crate::System::Xml::PositionInfo>,
            pub isProcessNamespaces: bool,
            pub schemaXmlDepth: i32,
            pub markupDepth: i32,
            pub builder: __il::Gc<crate::System::Xml::Schema::SchemaBuilder>,
            pub schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
            pub xdrSchema: __il::Gc<crate::System::Xml::Schema::SchemaInfo>,
            pub xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>,
            pub dummyDocument: __il::Gc<crate::System::Xml::XmlDocument>,
            pub processMarkup: bool,
            pub parentNode: __il::Gc<crate::System::Xml::XmlNode>,
            pub annotationNSManager: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
            pub xmlns: __il::Gc<__il::Il2CppString>,
            pub xmlCharType: crate::System::Xml::XmlCharType,
        }
        methods {
            inst fn CheckSchemaRoot(rootType: crate::System::Xml::Schema::SchemaType, code: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn CreateXmlNsAttribute(prefix: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute>;
            inst fn FinishParsing() -> crate::System::Xml::Schema::SchemaType;
            inst fn LoadAttributeNode() -> __il::Gc<crate::System::Xml::XmlAttribute>;
            inst fn LoadElementNode(root: bool) -> __il::Gc<crate::System::Xml::XmlElement>;
            inst fn LoadEntityReferenceInAttribute() -> __il::Gc<crate::System::Xml::XmlEntityReference>;
            ctor fn New(schemaType: crate::System::Xml::Schema::SchemaType, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            inst fn Parse(reader: __il::Gc<crate::System::Xml::XmlReader>, targetNamespace: __il::Gc<__il::Il2CppString>) -> crate::System::Xml::Schema::SchemaType;
            inst fn ParseReaderNode() -> bool;
            inst fn ProcessAppInfoDocMarkup(root: bool);
            inst fn StartParsing(reader: __il::Gc<crate::System::Xml::XmlReader>, targetNamespace: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(schemaType: crate::System::Xml::Schema::SchemaType, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>) = ".ctor";
            inst fn get_XdrSchema() -> __il::Gc<crate::System::Xml::Schema::SchemaInfo>;
            inst fn get_XmlSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
        }
    }
}
