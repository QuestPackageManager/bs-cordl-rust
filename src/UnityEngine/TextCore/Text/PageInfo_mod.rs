use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+PageInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "PageInfo", feature = "UnityEngine+TextCore+Text+PageInfo")]
    struct PageInfo {
        fields {
            pub firstCharacterIndex: i32,
            pub lastCharacterIndex: i32,
            pub ascender: f32,
            pub baseLine: f32,
            pub descender: f32,
        }
    }
}
