use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlLoader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlLoader", feature = "System+Xml+XmlLoader")]
    class XmlLoader: __il::Il2CppObject {
        fields {
            pub doc: __il::Gc<crate::System::Xml::XmlDocument>,
            pub reader: __il::Gc<crate::System::Xml::XmlReader>,
            pub preserveWhitespace: bool,
        }
        methods {
            inst fn CreateInnerXmlReader(xmlFragment: __il::Gc<__il::Il2CppString>, nt: crate::System::Xml::XmlNodeType, context: __il::Gc<crate::System::Xml::XmlParserContext>, doc: __il::Gc<crate::System::Xml::XmlDocument>) -> __il::Gc<crate::System::Xml::XmlReader>;
            inst fn EntitizeName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn ExpandEntity(ent: __il::Gc<crate::System::Xml::XmlEntity>);
            inst fn ExpandEntityReference(eref: __il::Gc<crate::System::Xml::XmlEntityReference>);
            inst fn GetContext(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlParserContext>;
            inst fn Load(doc: __il::Gc<crate::System::Xml::XmlDocument>, reader: __il::Gc<crate::System::Xml::XmlReader>, preserveWhitespace: bool);
            inst fn LoadAttributeNode() -> __il::Gc<crate::System::Xml::XmlAttribute>;
            inst fn LoadAttributeNodeDirect() -> __il::Gc<crate::System::Xml::XmlAttribute>;
            inst fn LoadAttributeValue(parent: __il::Gc<crate::System::Xml::XmlNode>, direct: bool);
            inst fn LoadDeclarationNode() -> __il::Gc<crate::System::Xml::XmlDeclaration>;
            inst fn LoadDefaultAttribute() -> __il::Gc<crate::System::Xml::XmlAttribute>;
            inst fn LoadDocSequence(parentDoc: __il::Gc<crate::System::Xml::XmlDocument>);
            inst fn LoadDocumentType(dtdInfo: __il::Gc<crate::System::Xml::IDtdInfo>, dtNode: __il::Gc<crate::System::Xml::XmlDocumentType>);
            inst fn LoadDocumentTypeNode() -> __il::Gc<crate::System::Xml::XmlDocumentType>;
            inst fn LoadEntityReferenceNode(direct: bool) -> __il::Gc<crate::System::Xml::XmlEntityReference>;
            inst fn LoadInnerXmlAttribute(node: __il::Gc<crate::System::Xml::XmlAttribute>, innerxmltext: __il::Gc<__il::Il2CppString>);
            inst fn LoadInnerXmlElement(node: __il::Gc<crate::System::Xml::XmlElement>, innerxmltext: __il::Gc<__il::Il2CppString>);
            inst fn LoadNode(skipOverWhitespace: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn LoadNodeDirect() -> __il::Gc<crate::System::Xml::XmlNode>;
            ctor fn New();
            inst fn ParseDocumentType_XmlDocumentType0(dtNode: __il::Gc<crate::System::Xml::XmlDocumentType>) = "ParseDocumentType";
            inst fn ParseDocumentType__cordl_bool_XmlResolver1(dtNode: __il::Gc<crate::System::Xml::XmlDocumentType>, bUseResolver: bool, resolver: __il::Gc<crate::System::Xml::XmlResolver>) = "ParseDocumentType";
            inst fn ParsePartialContent(parentNode: __il::Gc<crate::System::Xml::XmlNode>, innerxmltext: __il::Gc<__il::Il2CppString>, nt: crate::System::Xml::XmlNodeType) -> __il::Gc<crate::System::Xml::XmlNamespaceManager>;
            static fn ParseXmlDeclarationValue(strValue: __il::Gc<__il::Il2CppString>, version: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, encoding: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, standalone: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn ReadCurrentNode(doc: __il::Gc<crate::System::Xml::XmlDocument>, reader: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn RemoveDuplicateNamespace(elem: __il::Gc<crate::System::Xml::XmlElement>, mgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, fCheckElemAttrs: bool);
            static fn UnexpectedNodeType(nodetype: crate::System::Xml::XmlNodeType) -> __il::Gc<crate::System::Exception>;
            inst fn _ctor() = ".ctor";
        }
    }
}
