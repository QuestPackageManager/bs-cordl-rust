use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+Cache+XPathNode")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.Cache", "XPathNode", feature = "MS+Internal+Xml+Cache+XPathNode")]
    struct XPathNode {
        fields {
            pub _info: __il::Gc<crate::MS::Internal::Xml::Cache::XPathNodeInfoAtom>,
            pub _idxSibling: u16,
            pub _idxParent: u16,
            pub _idxSimilar: u16,
            pub _posOffset: u16,
            pub _props: u32,
            pub _value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetParent(pageNode: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>>) -> i32;
            inst fn GetSibling(pageNode: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>>) -> i32;
            inst fn get_CollapsedLinePosition() -> i32;
            inst fn get_Document() -> __il::Gc<crate::System::Xml::XPath::XPathDocument>;
            inst fn get_HasCollapsedText() -> bool;
            inst fn get_HasNamespaceDecls() -> bool;
            inst fn get_HasSibling() -> bool;
            inst fn get_IsText() -> bool;
            inst fn get_IsXmlNamespaceNode() -> bool;
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            inst fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NamespaceUri() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NodeType() -> crate::System::Xml::XPath::XPathNodeType;
            inst fn get_PageInfo() -> __il::Gc<crate::MS::Internal::Xml::Cache::XPathNodePageInfo>;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
