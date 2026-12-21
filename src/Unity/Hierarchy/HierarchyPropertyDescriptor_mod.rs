use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyPropertyDescriptor")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyPropertyDescriptor", feature = "Unity+Hierarchy+HierarchyPropertyDescriptor")]
    struct HierarchyPropertyDescriptor {
        fields {
            pub m_Size: i32,
            pub m_Type: crate::Unity::Hierarchy::HierarchyPropertyStorageType,
        }
        methods {
            inst fn set_Size(value: i32);
            inst fn set_Type(value: crate::Unity::Hierarchy::HierarchyPropertyStorageType);
        }
    }
}
