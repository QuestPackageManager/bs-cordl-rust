use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+Cache+XPathDocumentNavigator")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.Cache", "XPathDocumentNavigator", feature = "MS+Internal+Xml+Cache+XPathDocumentNavigator")]
    class XPathDocumentNavigator: crate::System::Xml::XPath::XPathNavigator {
        implements {
            crate::System::Xml::IXmlLineInfo,
        }
        fields {
            pub _pageCurrent: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>,
            pub _pageParent: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>,
            pub _idxCurrent: i32,
            pub _idxParent: i32,
        }
        methods {
            virtual(23) fn Clone() -> __il::Gc<crate::System::Xml::XPath::XPathNavigator>;
            inst fn GetPositionHashCode() -> i32;
            inst fn HasLineInfo() -> bool;
            virtual(33) fn IsSamePosition(other: __il::Gc<crate::System::Xml::XPath::XPathNavigator>) -> bool;
            virtual(30) fn MoveToFirstNamespace(namespaceScope: crate::System::Xml::XPath::XPathNamespaceScope) -> bool;
            virtual(31) fn MoveToNextNamespace(scope: crate::System::Xml::XPath::XPathNamespaceScope) -> bool;
            virtual(32) fn MoveToParent() -> bool;
            ctor fn New(pageCurrent: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>, idxCurrent: i32, pageParent: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>, idxParent: i32);
            inst fn _ctor(pageCurrent: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>, idxCurrent: i32, pageParent: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>, idxParent: i32) = ".ctor";
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            virtual(25) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(26) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            virtual(24) fn get_NodeType() -> crate::System::Xml::XPath::XPathNodeType;
            virtual(27) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(28) fn get_UnderlyingObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn get_Value() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
