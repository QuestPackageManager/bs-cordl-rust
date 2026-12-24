use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNode", feature = "System+Xml+XmlNode")]
    class XmlNode: __il::Il2CppObject, contract = XmlNode_Methods {
        implements {
            crate::System::Collections::IEnumerable,
            crate::System::ICloneable,
        }
        fields {
            pub parentNode: __il::Gc<crate::System::Xml::XmlNode>,
        }
        methods {
            virtual(53) fn AfterEvent(args: __il::Gc<crate::System::Xml::XmlNodeChangedEventArgs>);
            inst fn AncestorNode(node: __il::Gc<crate::System::Xml::XmlNode>) -> bool;
            virtual(26) fn AppendChild(newChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(27) fn AppendChildForLoad(newChild: __il::Gc<crate::System::Xml::XmlNode>, doc: __il::Gc<crate::System::Xml::XmlDocument>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn AppendChildText(builder: __il::Gc<crate::System::Text::StringBuilder>);
            virtual(52) fn BeforeEvent(args: __il::Gc<crate::System::Xml::XmlNodeChangedEventArgs>);
            virtual(30) fn CanInsertAfter(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> bool;
            virtual(29) fn CanInsertBefore(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> bool;
            abstract(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(33) fn CopyChildren(doc: __il::Gc<crate::System::Xml::XmlDocument>, container: __il::Gc<crate::System::Xml::XmlNode>, deep: bool);
            virtual(6) fn CreateNavigator() -> __il::Gc<crate::System::Xml::XPath::XPathNavigator>;
            virtual(50) fn FindChild(_cordl_type: crate::System::Xml::XmlNodeType) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(51) fn GetEventArgs(node: __il::Gc<crate::System::Xml::XmlNode>, oldParent: __il::Gc<crate::System::Xml::XmlNode>, newParent: __il::Gc<crate::System::Xml::XmlNode>, oldValue: __il::Gc<__il::Il2CppString>, newValue: __il::Gc<__il::Il2CppString>, action: crate::System::Xml::XmlNodeChangedAction) -> __il::Gc<crate::System::Xml::XmlNodeChangedEventArgs>;
            virtual(47) fn GetPrefixOfNamespace(namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetPrefixOfNamespaceStrict(namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn HasReadOnlyParent(n: __il::Gc<crate::System::Xml::XmlNode>) -> bool;
            virtual(23) fn InsertAfter(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(22) fn InsertBefore(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(28) fn IsValidChildType(_cordl_type: crate::System::Xml::XmlNodeType) -> bool;
            static fn NestTextNodes(prevNode: __il::Gc<crate::System::Xml::XmlNode>, nextNode: __il::Gc<crate::System::Xml::XmlNode>);
            ctor fn New_0();
            ctor fn New_XmlDocument1(doc: __il::Gc<crate::System::Xml::XmlDocument>);
            virtual(25) fn PrependChild(newChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(46) fn RemoveAll();
            virtual(24) fn RemoveChild(oldChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(48) fn SetParent(node: __il::Gc<crate::System::Xml::XmlNode>);
            virtual(49) fn SetParentForLoad(node: __il::Gc<crate::System::Xml::XmlNode>);
            static fn SplitName(name: __il::Gc<__il::Il2CppString>, prefix: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, localName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            static fn UnnestTextNodes(prevNode: __il::Gc<crate::System::Xml::XmlNode>, nextNode: __il::Gc<crate::System::Xml::XmlNode>);
            abstract(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            abstract(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlDocument1(doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(15) fn get_Attributes() -> __il::Gc<crate::System::Xml::XmlAttributeCollection>;
            virtual(43) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_ChildNodes() -> __il::Gc<crate::System::Xml::XmlNodeList>;
            inst fn get_Document() -> __il::Gc<crate::System::Xml::XmlDocument>;
            virtual(17) fn get_FirstChild() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(31) fn get_HasChildNodes() -> bool;
            virtual(39) fn get_InnerText() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn get_IsContainer() -> bool;
            virtual(38) fn get_IsReadOnly() -> bool;
            virtual(58) fn get_IsText() -> bool;
            virtual(18) fn get_LastChild() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(20) fn get_LastNode() -> __il::Gc<crate::System::Xml::XmlLinkedNode>;
            abstract(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            abstract(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(34) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_NextSibling() -> __il::Gc<crate::System::Xml::XmlNode>;
            abstract(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(16) fn get_OwnerDocument() -> __il::Gc<crate::System::Xml::XmlDocument>;
            virtual(11) fn get_ParentNode() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(35) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn get_PreviousSibling() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(59) fn get_PreviousText() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(42) fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>;
            virtual(8) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(57) fn get_XPLocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(56) fn get_XPNodeType() -> crate::System::Xml::XPath::XPathNodeType;
            virtual(55) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(54) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
            virtual(40) fn set_InnerText(value: __il::Gc<__il::Il2CppString>);
            virtual(41) fn set_InnerXml(value: __il::Gc<__il::Il2CppString>);
            virtual(21) fn set_LastNode(value: __il::Gc<crate::System::Xml::XmlLinkedNode>);
            virtual(36) fn set_Prefix(value: __il::Gc<__il::Il2CppString>);
            virtual(9) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
