use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_WordInfo")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_WordInfo", feature = "TMPro+TMP_WordInfo")]
    struct TMP_WordInfo {
        fields {
            pub textComponent: __il::Gc<crate::TMPro::TMP_Text>,
            pub firstCharacterIndex: i32,
            pub lastCharacterIndex: i32,
            pub characterCount: i32,
        }
        methods {
            inst fn GetWord() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
