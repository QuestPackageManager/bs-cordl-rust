use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDocumentType")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDocumentType", feature = "System+Xml+XmlDocumentType")]
    class XmlDocumentType: crate::System::Xml::XmlLinkedNode {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub publicId: __il::Gc<__il::Il2CppString>,
            pub systemId: __il::Gc<__il::Il2CppString>,
            pub internalSubset: __il::Gc<__il::Il2CppString>,
            pub namespaces: bool,
            pub entities: __il::Gc<crate::System::Xml::XmlNamedNodeMap>,
            pub notations: __il::Gc<crate::System::Xml::XmlNamedNodeMap>,
            pub schemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>,
        }
        methods {
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            ctor fn New(name: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            virtual(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            inst fn get_DtdSchemaInfo() -> __il::Gc<crate::System::Xml::Schema::SchemaInfo>;
            inst fn get_Entities() -> __il::Gc<crate::System::Xml::XmlNamedNodeMap>;
            inst fn get_InternalSubset() -> __il::Gc<__il::Il2CppString>;
            virtual(38) fn get_IsReadOnly() -> bool;
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Notations() -> __il::Gc<crate::System::Xml::XmlNamedNodeMap>;
            inst fn get_ParseWithNamespaces() -> bool;
            inst fn get_PublicId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SystemId() -> __il::Gc<__il::Il2CppString>;
            inst fn set_DtdSchemaInfo(value: __il::Gc<crate::System::Xml::Schema::SchemaInfo>);
        }
    }
}
