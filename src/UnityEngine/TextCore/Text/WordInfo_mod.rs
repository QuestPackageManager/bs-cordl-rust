use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+WordInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "WordInfo", feature = "UnityEngine+TextCore+Text+WordInfo")]
    struct WordInfo {
        fields {
            pub firstCharacterIndex: i32,
            pub lastCharacterIndex: i32,
            pub characterCount: i32,
        }
    }
}
