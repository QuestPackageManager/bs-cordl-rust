use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlAttribute")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlAttribute", feature = "System+Xml+XmlAttribute")]
    class XmlAttribute: crate::System::Xml::XmlNode {
        fields {
            pub name: __il::Gc<crate::System::Xml::XmlName>,
            pub lastChild: __il::Gc<crate::System::Xml::XmlLinkedNode>,
        }
        methods {
            virtual(26) fn AppendChild(newChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(27) fn AppendChildForLoad(newChild: __il::Gc<crate::System::Xml::XmlNode>, doc: __il::Gc<crate::System::Xml::XmlDocument>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(23) fn InsertAfter(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(22) fn InsertBefore(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(28) fn IsValidChildType(_cordl_type: crate::System::Xml::XmlNodeType) -> bool;
            ctor fn New_Il2CppString_Il2CppString_Il2CppString_XmlDocument1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            ctor fn New_XmlName_XmlDocument0(name: __il::Gc<crate::System::Xml::XmlName>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            inst fn PrepareOwnerElementInElementIdAttrMap() -> bool;
            virtual(25) fn PrependChild(newChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(24) fn RemoveChild(oldChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn ResetOwnerElementInElementIdAttrMap(oldInnerText: __il::Gc<__il::Il2CppString>);
            virtual(48) fn SetParent(node: __il::Gc<crate::System::Xml::XmlNode>);
            virtual(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString_XmlDocument1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            inst fn _ctor_XmlName_XmlDocument0(name: __il::Gc<crate::System::Xml::XmlName>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(43) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn get_IsContainer() -> bool;
            inst fn get_IsNamespace() -> bool;
            virtual(20) fn get_LastNode() -> __il::Gc<crate::System::Xml::XmlLinkedNode>;
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_LocalNameHash() -> i32;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(34) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(16) fn get_OwnerDocument() -> __il::Gc<crate::System::Xml::XmlDocument>;
            virtual(61) fn get_OwnerElement() -> __il::Gc<crate::System::Xml::XmlElement>;
            virtual(11) fn get_ParentNode() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(35) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(42) fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>;
            virtual(60) fn get_Specified() -> bool;
            virtual(8) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(57) fn get_XPLocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(56) fn get_XPNodeType() -> crate::System::Xml::XPath::XPathNodeType;
            virtual(55) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlName() -> __il::Gc<crate::System::Xml::XmlName>;
            virtual(54) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
            virtual(40) fn set_InnerText(value: __il::Gc<__il::Il2CppString>);
            virtual(41) fn set_InnerXml(value: __il::Gc<__il::Il2CppString>);
            virtual(21) fn set_LastNode(value: __il::Gc<crate::System::Xml::XmlLinkedNode>);
            virtual(36) fn set_Prefix(value: __il::Gc<__il::Il2CppString>);
            virtual(9) fn set_Value(value: __il::Gc<__il::Il2CppString>);
            inst fn set_XmlName(value: __il::Gc<crate::System::Xml::XmlName>);
        }
    }
}
