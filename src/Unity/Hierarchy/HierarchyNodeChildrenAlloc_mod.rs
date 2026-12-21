use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeChildrenAlloc")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeChildrenAlloc", feature = "Unity+Hierarchy+HierarchyNodeChildrenAlloc")]
    struct HierarchyNodeChildrenAlloc, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<32, u64>,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+HierarchyNodeChildrenAlloc+_Reserved_e__FixedBuffer")]
            pub _Reserved_e__FixedBuffer = crate::Unity::Hierarchy::HierarchyNodeChildrenAlloc__Reserved_e__FixedBuffer;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeChildrenAlloc+_Reserved_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeChildrenAlloc/<Reserved>e__FixedBuffer", feature = "Unity+Hierarchy+HierarchyNodeChildrenAlloc+_Reserved_e__FixedBuffer")]
    struct HierarchyNodeChildrenAlloc__Reserved_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i32,
            __cordl_padding: crate::__cordl::Padding<8, u8>,
        }
    }
}
