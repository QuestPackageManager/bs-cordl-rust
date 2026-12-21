use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IndirectDrawInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IndirectDrawInfo", feature = "UnityEngine+Rendering+IndirectDrawInfo")]
    struct IndirectDrawInfo {
        fields {
            pub indexCount: u32,
            pub firstIndex: u32,
            pub baseVertex: u32,
            pub firstInstanceGlobalIndex: u32,
            pub maxInstanceCountAndTopology: u32,
        }
    }
}
