use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeFlags")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeFlags")]
    enum HierarchyNodeFlags: u32 {
        Cut = 4u32,
        Expanded = 1u32,
        Hidden = 8u32,
        None = 0u32,
        Selected = 2u32,
    }
}
