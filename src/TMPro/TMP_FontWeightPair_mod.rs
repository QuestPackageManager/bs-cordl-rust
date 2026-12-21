use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_FontWeightPair")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_FontWeightPair", feature = "TMPro+TMP_FontWeightPair")]
    struct TMP_FontWeightPair {
        fields {
            pub regularTypeface: __il::Gc<crate::TMPro::TMP_FontAsset>,
            pub italicTypeface: __il::Gc<crate::TMPro::TMP_FontAsset>,
        }
    }
}
