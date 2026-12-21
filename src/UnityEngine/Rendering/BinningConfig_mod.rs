use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BinningConfig")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BinningConfig", feature = "UnityEngine+Rendering+BinningConfig")]
    struct BinningConfig {
        fields {
            pub viewCount: i32,
            pub supportsCrossFade: bool,
            pub supportsMotionCheck: bool,
        }
        methods {
            inst fn get_visibilityConfigCount() -> i32;
        }
    }
}
