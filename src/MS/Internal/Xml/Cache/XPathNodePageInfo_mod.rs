use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+Cache+XPathNodePageInfo")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.Cache", "XPathNodePageInfo", feature = "MS+Internal+Xml+Cache+XPathNodePageInfo")]
    class XPathNodePageInfo: __il::Il2CppObject {
        fields {
            pub _pageNum: i32,
            pub _nodeCount: i32,
            pub _pageNext: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>,
        }
        methods {
            inst fn get_NextPage() -> __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>;
            inst fn get_NodeCount() -> i32;
            inst fn get_PageNumber() -> i32;
        }
    }
}
