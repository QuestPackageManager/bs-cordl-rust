use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PreTile")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PreTile", feature = "UnityEngine+Rendering+Universal+PreTile")]
    struct PreTile {
        fields {
            pub planeLeft: crate::Unity::Mathematics::float4,
            pub planeRight: crate::Unity::Mathematics::float4,
            pub planeBottom: crate::Unity::Mathematics::float4,
            pub planeTop: crate::Unity::Mathematics::float4,
        }
    }
}
