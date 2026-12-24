use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorAlphaVariationSO")]
cordl_type! {
    #[il2cpp("", "ColorAlphaVariationSO", feature = "ColorAlphaVariationSO")]
    class ColorAlphaVariationSO: crate::GlobalNamespace::ColorSO, marker = UnityObject {
        fields {
            pub _baseColor: __il::Gc<crate::GlobalNamespace::NoAlphaColorSO>,
            pub _alpha: __il::Gc<crate::GlobalNamespace::AlphaSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_alpha() -> __il::Gc<crate::GlobalNamespace::AlphaSO>;
            inst fn get_baseColor() -> __il::Gc<crate::GlobalNamespace::NoAlphaColorSO>;
            virtual(5) fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
