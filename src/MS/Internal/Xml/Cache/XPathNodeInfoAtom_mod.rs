use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+Cache+XPathNodeInfoAtom")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.Cache", "XPathNodeInfoAtom", feature = "MS+Internal+Xml+Cache+XPathNodeInfoAtom")]
    class XPathNodeInfoAtom: __il::Il2CppObject {
        fields {
            pub _localName: __il::Gc<__il::Il2CppString>,
            pub _namespaceUri: __il::Gc<__il::Il2CppString>,
            pub _prefix: __il::Gc<__il::Il2CppString>,
            pub _pageParent: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>,
            pub _pageSibling: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>,
            pub _doc: __il::Gc<crate::System::Xml::XPath::XPathDocument>,
            pub _lineNumBase: i32,
            pub _linePosBase: i32,
            pub _pageInfo: __il::Gc<crate::MS::Internal::Xml::Cache::XPathNodePageInfo>,
        }
        methods {
            inst fn get_Document() -> __il::Gc<crate::System::Xml::XPath::XPathDocument>;
            inst fn get_LineNumberBase() -> i32;
            inst fn get_LinePositionBase() -> i32;
            inst fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NamespaceUri() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PageInfo() -> __il::Gc<crate::MS::Internal::Xml::Cache::XPathNodePageInfo>;
            inst fn get_ParentPage() -> __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SiblingPage() -> __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>;
        }
    }
}
