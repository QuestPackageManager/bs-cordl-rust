use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalSubDrawCall")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalSubDrawCall", feature = "UnityEngine+Rendering+Universal+DecalSubDrawCall")]
    struct DecalSubDrawCall {
        fields {
            pub start: i32,
            pub end: i32,
        }
        methods {
            inst fn get_count() -> i32;
        }
    }
}
