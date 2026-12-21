use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDocumentFragment")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDocumentFragment", feature = "System+Xml+XmlDocumentFragment")]
    class XmlDocumentFragment: crate::System::Xml::XmlNode {
        fields {
            pub lastChild: __il::Gc<crate::System::Xml::XmlLinkedNode>,
        }
        methods {
            virtual(30) fn CanInsertAfter(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> bool;
            virtual(29) fn CanInsertBefore(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> bool;
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(28) fn IsValidChildType(_cordl_type: crate::System::Xml::XmlNodeType) -> bool;
            ctor fn New(ownerDocument: __il::Gc<crate::System::Xml::XmlDocument>);
            virtual(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor(ownerDocument: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(19) fn get_IsContainer() -> bool;
            virtual(20) fn get_LastNode() -> __il::Gc<crate::System::Xml::XmlLinkedNode>;
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(16) fn get_OwnerDocument() -> __il::Gc<crate::System::Xml::XmlDocument>;
            virtual(11) fn get_ParentNode() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(56) fn get_XPNodeType() -> crate::System::Xml::XPath::XPathNodeType;
            virtual(41) fn set_InnerXml(value: __il::Gc<__il::Il2CppString>);
            virtual(21) fn set_LastNode(value: __il::Gc<crate::System::Xml::XmlLinkedNode>);
        }
    }
}
