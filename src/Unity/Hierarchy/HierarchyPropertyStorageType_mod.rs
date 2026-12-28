use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyPropertyStorageType")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyPropertyStorageType")]
    enum HierarchyPropertyStorageType: i32 {
        Sparse = 0i32,
        Default = 1i32,
        Blob = 2i32,
        ;
        Dense = Default,
    }
}
