use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+TransformUpdatePacket")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "TransformUpdatePacket", feature = "UnityEngine+Rendering+TransformUpdatePacket")]
    struct TransformUpdatePacket {
        fields {
            pub localToWorld0: crate::Unity::Mathematics::float4,
            pub localToWorld1: crate::Unity::Mathematics::float4,
            pub localToWorld2: crate::Unity::Mathematics::float4,
        }
    }
}
