use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+Cache+XPathNodeHelper")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.Cache", "XPathNodeHelper", feature = "MS+Internal+Xml+Cache+XPathNodeHelper")]
    class XPathNodeHelper: __il::Il2CppObject, contract = XPathNodeHelper_Methods {
        methods {
            static fn GetInScopeNamespaces(pageElem: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>, idxElem: i32, pageNmsp: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>>) -> i32;
            static fn GetLocalNamespaces(pageElem: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>, idxElem: i32, pageNmsp: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>>) -> i32;
            static fn GetLocation(pageNode: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>, idxNode: i32) -> i32;
            static fn GetNonDescendant(pageNode: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>>, idxNode: __il::ByRefMut<i32>) -> bool;
            static fn GetParent(pageNode: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>>, idxNode: __il::ByRefMut<i32>) -> bool;
            static fn GetTextFollowing(pageCurrent: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>>, idxCurrent: __il::ByRefMut<i32>, pageEnd: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>, idxEnd: i32) -> bool;
        }
    }
}
