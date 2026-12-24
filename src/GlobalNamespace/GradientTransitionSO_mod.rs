use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GradientTransitionSO")]
cordl_type! {
    #[il2cpp("", "GradientTransitionSO", feature = "GradientTransitionSO")]
    class GradientTransitionSO: crate::GlobalNamespace::BaseTransitionSO, marker = UnityObject {
        fields {
            pub _normalColor1: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _normalColor2: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _highlightColor1: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _highlightColor2: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _pressedColor1: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _pressedColor2: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _disabledColor1: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _disabledColor2: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _selectedColor1: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _selectedColor2: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _selectedAndHighlightedColor1: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _selectedAndHighlightedColor2: __il::Gc<crate::GlobalNamespace::ColorSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disabledColor1() -> crate::UnityEngine::Color;
            inst fn get_disabledColor2() -> crate::UnityEngine::Color;
            inst fn get_highlightColor1() -> crate::UnityEngine::Color;
            inst fn get_highlightColor2() -> crate::UnityEngine::Color;
            inst fn get_normalColor1() -> crate::UnityEngine::Color;
            inst fn get_normalColor2() -> crate::UnityEngine::Color;
            inst fn get_pressedColor1() -> crate::UnityEngine::Color;
            inst fn get_pressedColor2() -> crate::UnityEngine::Color;
            inst fn get_selectedAndHighlightedColor1() -> crate::UnityEngine::Color;
            inst fn get_selectedAndHighlightedColor2() -> crate::UnityEngine::Color;
            inst fn get_selectedColor1() -> crate::UnityEngine::Color;
            inst fn get_selectedColor2() -> crate::UnityEngine::Color;
        }
    }
}
