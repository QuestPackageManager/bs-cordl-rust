use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XPath+XPathDocument")]
cordl_type! {
    #[il2cpp("System.Xml.XPath", "XPathDocument", feature = "System+Xml+XPath+XPathDocument")]
    class XPathDocument: __il::Il2CppObject {
        fields {
            pub pageXmlNmsp: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>,
            pub idxXmlNmsp: i32,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub hasLineInfo: bool,
            pub mapNmsp: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::MS::Internal::Xml::Cache::XPathNodeRef, crate::MS::Internal::Xml::Cache::XPathNodeRef>>,
        }
        methods {
            inst fn GetXmlNamespaceNode(pageXmlNmsp: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>>) -> i32;
            inst fn LookupNamespaces(pageElem: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>, idxElem: i32, pageNmsp: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>>) -> i32;
            inst fn get_HasLineInfo() -> bool;
            inst fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
        }
    }
}
