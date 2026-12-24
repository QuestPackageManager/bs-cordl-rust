use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorTransitionSO")]
cordl_type! {
    #[il2cpp("", "ColorTransitionSO", feature = "ColorTransitionSO")]
    class ColorTransitionSO: crate::GlobalNamespace::BaseTransitionSO, marker = UnityObject {
        fields {
            pub _normalColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _highlightedColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _pressedColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _disabledColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _selectedColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _selectedAndHighlightedColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disabledColor() -> crate::UnityEngine::Color;
            inst fn get_highlightedColor() -> crate::UnityEngine::Color;
            inst fn get_normalColor() -> crate::UnityEngine::Color;
            inst fn get_pressedColor() -> crate::UnityEngine::Color;
            inst fn get_selectedAndHighlightedColor() -> crate::UnityEngine::Color;
            inst fn get_selectedColor() -> crate::UnityEngine::Color;
        }
    }
}
