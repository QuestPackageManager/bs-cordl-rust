use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+DocumentXPathNavigator")]
cordl_type! {
    #[il2cpp("System.Xml", "DocumentXPathNavigator", feature = "System+Xml+DocumentXPathNavigator")]
    class DocumentXPathNavigator: crate::System::Xml::XPath::XPathNavigator {
        fields {
            pub document: __il::Gc<crate::System::Xml::XmlDocument>,
            pub source: __il::Gc<crate::System::Xml::XmlNode>,
            pub attributeIndex: i32,
            pub namespaceParent: __il::Gc<crate::System::Xml::XmlElement>,
        }
        methods {
            inst fn CalibrateText();
            static fn CheckAttributePosition(attribute: __il::Gc<crate::System::Xml::XmlAttribute>, attributes: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlAttributeCollection>>, index: i32) -> bool;
            virtual(23) fn Clone() -> __il::Gc<crate::System::Xml::XPath::XPathNavigator>;
            virtual(33) fn IsSamePosition(other: __il::Gc<crate::System::Xml::XPath::XPathNavigator>) -> bool;
            virtual(20) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(30) fn MoveToFirstNamespace(scope: crate::System::Xml::XPath::XPathNamespaceScope) -> bool;
            static fn MoveToFirstNamespaceGlobal(attributes: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlAttributeCollection>>, index: __il::ByRefMut<i32>) -> bool;
            static fn MoveToFirstNamespaceLocal(attributes: __il::Gc<crate::System::Xml::XmlAttributeCollection>, index: __il::ByRefMut<i32>) -> bool;
            virtual(29) fn MoveToNamespace(name: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(31) fn MoveToNextNamespace(scope: crate::System::Xml::XPath::XPathNamespaceScope) -> bool;
            static fn MoveToNextNamespaceGlobal(attributes: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlAttributeCollection>>, index: __il::ByRefMut<i32>) -> bool;
            static fn MoveToNextNamespaceLocal(attributes: __il::Gc<crate::System::Xml::XmlAttributeCollection>, index: __il::ByRefMut<i32>) -> bool;
            virtual(32) fn MoveToParent() -> bool;
            ctor fn New_DocumentXPathNavigator1(other: __il::Gc<crate::System::Xml::DocumentXPathNavigator>);
            ctor fn New_XmlDocument_XmlNode0(document: __il::Gc<crate::System::Xml::XmlDocument>, node: __il::Gc<crate::System::Xml::XmlNode>);
            inst fn NextSibling(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn NextSiblingTail(node: __il::Gc<crate::System::Xml::XmlNode>, sibling: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn ParentNode(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn ParentNodeTail(parent: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn PathHasDuplicateNamespace(top: __il::Gc<crate::System::Xml::XmlElement>, bottom: __il::Gc<crate::System::Xml::XmlElement>, localName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn PreviousText(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn PreviousTextTail(node: __il::Gc<crate::System::Xml::XmlNode>, text: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            static fn ResetAttributePosition(attribute: __il::Gc<crate::System::Xml::XmlAttribute>, attributes: __il::Gc<crate::System::Xml::XmlAttributeCollection>, index: __il::ByRefMut<i32>) -> bool;
            inst fn ResetPosition(node: __il::Gc<crate::System::Xml::XmlNode>);
            inst fn _ctor_DocumentXPathNavigator1(other: __il::Gc<crate::System::Xml::DocumentXPathNavigator>) = ".ctor";
            inst fn _ctor_XmlDocument_XmlNode0(document: __il::Gc<crate::System::Xml::XmlDocument>, node: __il::Gc<crate::System::Xml::XmlNode>) = ".ctor";
            virtual(25) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(26) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            virtual(24) fn get_NodeType() -> crate::System::Xml::XPath::XPathNodeType;
            virtual(27) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(34) fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>;
            virtual(28) fn get_UnderlyingObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ValueDocument() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ValueText() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
