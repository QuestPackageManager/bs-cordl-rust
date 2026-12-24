use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialSwapTransitionSO")]
cordl_type! {
    #[il2cpp("", "MaterialSwapTransitionSO", feature = "MaterialSwapTransitionSO")]
    class MaterialSwapTransitionSO: crate::GlobalNamespace::BaseTransitionSO, marker = UnityObject {
        fields {
            pub _normalMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _highlightedMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _pressedMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _disabledMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _selectedMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _selectedAndHighlightedMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disabledMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_highlightedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_normalMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_pressedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_selectedAndHighlightedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_selectedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}
