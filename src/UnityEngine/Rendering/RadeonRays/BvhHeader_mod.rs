use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+BvhHeader")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "BvhHeader", feature = "UnityEngine+Rendering+RadeonRays+BvhHeader")]
    struct BvhHeader {
        fields {
            pub internalNodeCount: u32,
            pub leafNodeCount: u32,
            pub root: u32,
            pub unused: u32,
            pub globalAabbMin: crate::Unity::Mathematics::float3,
            pub globalAabbMax: crate::Unity::Mathematics::float3,
            pub unused3: crate::Unity::Mathematics::uint3,
            pub unused4: crate::Unity::Mathematics::uint3,
        }
    }
}
