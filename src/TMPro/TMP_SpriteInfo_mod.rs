use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_SpriteInfo")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_SpriteInfo", feature = "TMPro+TMP_SpriteInfo")]
    struct TMP_SpriteInfo {
        fields {
            pub spriteIndex: i32,
            pub characterIndex: i32,
            pub vertexIndex: i32,
        }
    }
}
