use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeChildrenAlloc")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeChildrenAlloc", feature = "Unity+Hierarchy+HierarchyNodeChildrenAlloc")]
    struct HierarchyNodeChildrenAlloc, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<32, u64>,
        }
    }
}
