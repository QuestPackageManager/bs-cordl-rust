use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CanvasGroupTransitionSO")]
cordl_type! {
    #[il2cpp("", "CanvasGroupTransitionSO", feature = "CanvasGroupTransitionSO")]
    class CanvasGroupTransitionSO: crate::GlobalNamespace::BaseTransitionSO, marker = UnityObject {
        fields {
            pub _normalAlpha: f32,
            pub _highlightedAlpha: f32,
            pub _pressedAlpha: f32,
            pub _disabledAlpha: f32,
            pub _selectedAlpha: f32,
            pub _selectedAndHighlightedAlpha: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disabledAlpha() -> f32;
            inst fn get_highlightedAlpha() -> f32;
            inst fn get_normalAlpha() -> f32;
            inst fn get_pressedAlpha() -> f32;
            inst fn get_selectedAlpha() -> f32;
            inst fn get_selectedAndHighlightedAlpha() -> f32;
        }
    }
}
