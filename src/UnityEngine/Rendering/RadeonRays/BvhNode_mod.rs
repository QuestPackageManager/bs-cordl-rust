use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+BvhNode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "BvhNode", feature = "UnityEngine+Rendering+RadeonRays+BvhNode")]
    struct BvhNode {
        fields {
            pub child0: u32,
            pub child1: u32,
            pub parent: u32,
            pub update: u32,
            pub aabb0_min: crate::Unity::Mathematics::float3,
            pub aabb0_max: crate::Unity::Mathematics::float3,
            pub aabb1_min: crate::Unity::Mathematics::float3,
            pub aabb1_max: crate::Unity::Mathematics::float3,
        }
    }
}
