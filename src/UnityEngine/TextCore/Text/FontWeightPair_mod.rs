use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FontWeightPair")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "FontWeightPair", feature = "UnityEngine+TextCore+Text+FontWeightPair")]
    struct FontWeightPair {
        fields {
            pub regularTypeface: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
            pub italicTypeface: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
        }
    }
}
