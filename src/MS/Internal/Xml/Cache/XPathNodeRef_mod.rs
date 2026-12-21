use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+Cache+XPathNodeRef")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.Cache", "XPathNodeRef", feature = "MS+Internal+Xml+Cache+XPathNodeRef")]
    struct XPathNodeRef {
        fields {
            pub _page: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>,
            pub _idx: i32,
        }
        methods {
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(page: __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>, idx: i32) = ".ctor";
            inst fn get_Index() -> i32;
            inst fn get_Page() -> __il::Gc<__il::Il2CppArray<crate::MS::Internal::Xml::Cache::XPathNode>>;
        }
    }
}
