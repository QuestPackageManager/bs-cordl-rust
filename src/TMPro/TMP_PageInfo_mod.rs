use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_PageInfo")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_PageInfo", feature = "TMPro+TMP_PageInfo")]
    struct TMP_PageInfo {
        fields {
            pub firstCharacterIndex: i32,
            pub lastCharacterIndex: i32,
            pub ascender: f32,
            pub baseLine: f32,
            pub descender: f32,
        }
    }
}
