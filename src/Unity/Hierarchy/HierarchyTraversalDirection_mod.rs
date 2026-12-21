use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyTraversalDirection")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyTraversalDirection")]
    enum HierarchyTraversalDirection: u32 {
        Children = 1u32,
        Parents = 0u32,
    }
}
