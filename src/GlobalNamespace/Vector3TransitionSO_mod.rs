use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Vector3TransitionSO")]
cordl_type! {
    #[il2cpp("", "Vector3TransitionSO", feature = "Vector3TransitionSO")]
    class Vector3TransitionSO: crate::GlobalNamespace::BaseTransitionSO, marker = UnityObject {
        fields {
            pub _normalState: crate::UnityEngine::Vector3,
            pub _highlightedState: crate::UnityEngine::Vector3,
            pub _pressedState: crate::UnityEngine::Vector3,
            pub _disabledState: crate::UnityEngine::Vector3,
            pub _selectedState: crate::UnityEngine::Vector3,
            pub _selectedAndHighlightedState: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disabledState() -> crate::UnityEngine::Vector3;
            inst fn get_highlightedState() -> crate::UnityEngine::Vector3;
            inst fn get_normalState() -> crate::UnityEngine::Vector3;
            inst fn get_pressedState() -> crate::UnityEngine::Vector3;
            inst fn get_selectedAndHighlightedState() -> crate::UnityEngine::Vector3;
            inst fn get_selectedState() -> crate::UnityEngine::Vector3;
        }
    }
}
