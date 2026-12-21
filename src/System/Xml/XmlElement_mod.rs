use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlElement")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlElement", feature = "System+Xml+XmlElement")]
    class XmlElement: crate::System::Xml::XmlLinkedNode {
        fields {
            pub name: __il::Gc<crate::System::Xml::XmlName>,
            pub attributes: __il::Gc<crate::System::Xml::XmlAttributeCollection>,
            pub lastChild: __il::Gc<crate::System::Xml::XmlLinkedNode>,
        }
        methods {
            virtual(27) fn AppendChildForLoad(newChild: __il::Gc<crate::System::Xml::XmlNode>, doc: __il::Gc<crate::System::Xml::XmlDocument>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(63) fn GetAttributeNode_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute> = "GetAttributeNode";
            virtual(67) fn GetAttributeNode_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute> = "GetAttributeNode";
            virtual(61) fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(65) fn GetAttribute_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(69) fn HasAttribute(name: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(28) fn IsValidChildType(_cordl_type: crate::System::Xml::XmlNodeType) -> bool;
            ctor fn New_Il2CppString_Il2CppString_Il2CppString_XmlDocument1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            ctor fn New_XmlName__cordl_bool_XmlDocument0(name: __il::Gc<crate::System::Xml::XmlName>, empty: bool, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            virtual(46) fn RemoveAll();
            virtual(70) fn RemoveAllAttributes();
            inst fn RemoveAllChildren();
            virtual(68) fn SetAttributeNode_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute> = "SetAttributeNode";
            virtual(64) fn SetAttributeNode_XmlAttribute0(newAttr: __il::Gc<crate::System::Xml::XmlAttribute>) -> __il::Gc<crate::System::Xml::XmlAttribute> = "SetAttributeNode";
            virtual(66) fn SetAttribute_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "SetAttribute";
            virtual(62) fn SetAttribute_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "SetAttribute";
            virtual(48) fn SetParent(node: __il::Gc<crate::System::Xml::XmlNode>);
            virtual(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            static fn WriteElementTo(writer: __il::Gc<crate::System::Xml::XmlWriter>, e: __il::Gc<crate::System::Xml::XmlElement>);
            inst fn WriteStartElement(w: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString_XmlDocument1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            inst fn _ctor_XmlName__cordl_bool_XmlDocument0(name: __il::Gc<crate::System::Xml::XmlName>, empty: bool, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(15) fn get_Attributes() -> __il::Gc<crate::System::Xml::XmlAttributeCollection>;
            virtual(60) fn get_HasAttributes() -> bool;
            virtual(39) fn get_InnerText() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn get_IsContainer() -> bool;
            inst fn get_IsEmpty() -> bool;
            virtual(20) fn get_LastNode() -> __il::Gc<crate::System::Xml::XmlLinkedNode>;
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(34) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_NextSibling() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(16) fn get_OwnerDocument() -> __il::Gc<crate::System::Xml::XmlDocument>;
            virtual(11) fn get_ParentNode() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(35) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(42) fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>;
            virtual(57) fn get_XPLocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(56) fn get_XPNodeType() -> crate::System::Xml::XPath::XPathNodeType;
            inst fn get_XmlName() -> __il::Gc<crate::System::Xml::XmlName>;
            virtual(40) fn set_InnerText(value: __il::Gc<__il::Il2CppString>);
            virtual(41) fn set_InnerXml(value: __il::Gc<__il::Il2CppString>);
            inst fn set_IsEmpty(value: bool);
            virtual(21) fn set_LastNode(value: __il::Gc<crate::System::Xml::XmlLinkedNode>);
            virtual(36) fn set_Prefix(value: __il::Gc<__il::Il2CppString>);
            inst fn set_XmlName(value: __il::Gc<crate::System::Xml::XmlName>);
        }
    }
}
