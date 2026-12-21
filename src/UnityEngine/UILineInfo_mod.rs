use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UILineInfo")]
cordl_type! {
    #[il2cpp("UnityEngine", "UILineInfo", feature = "UnityEngine+UILineInfo")]
    struct UILineInfo {
        fields {
            pub startCharIdx: i32,
            pub height: i32,
            pub topY: f32,
            pub leading: f32,
        }
    }
}
