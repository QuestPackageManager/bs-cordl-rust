use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatTransitionSO")]
cordl_type! {
    #[il2cpp("", "FloatTransitionSO", feature = "FloatTransitionSO")]
    class FloatTransitionSO: crate::GlobalNamespace::BaseTransitionSO, marker = UnityObject {
        fields {
            pub _normalState: f32,
            pub _highlightedState: f32,
            pub _pressedState: f32,
            pub _disabledState: f32,
            pub _selectedState: f32,
            pub _selectedAndHighlightedState: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disabledState() -> f32;
            inst fn get_highlightedState() -> f32;
            inst fn get_normalState() -> f32;
            inst fn get_pressedState() -> f32;
            inst fn get_selectedAndHighlightedState() -> f32;
            inst fn get_selectedState() -> f32;
        }
    }
}
