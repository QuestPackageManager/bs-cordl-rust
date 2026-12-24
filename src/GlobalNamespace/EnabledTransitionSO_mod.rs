use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnabledTransitionSO")]
cordl_type! {
    #[il2cpp("", "EnabledTransitionSO", feature = "EnabledTransitionSO")]
    class EnabledTransitionSO: crate::GlobalNamespace::BaseTransitionSO, marker = UnityObject {
        fields {
            pub _normalState: bool,
            pub _highlightedState: bool,
            pub _pressedState: bool,
            pub _disabledState: bool,
            pub _selectedState: bool,
            pub _selectedAndHighlightedState: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disabledState() -> bool;
            inst fn get_highlightedState() -> bool;
            inst fn get_normalState() -> bool;
            inst fn get_pressedState() -> bool;
            inst fn get_selectedAndHighlightedState() -> bool;
            inst fn get_selectedState() -> bool;
        }
    }
}
