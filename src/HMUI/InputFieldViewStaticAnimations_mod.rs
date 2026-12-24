use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+InputFieldViewStaticAnimations")]
cordl_type! {
    #[il2cpp("HMUI", "InputFieldViewStaticAnimations", feature = "HMUI+InputFieldViewStaticAnimations")]
    class InputFieldViewStaticAnimations: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _inputFieldView: __il::Gc<crate::HMUI::InputFieldView>,
            pub _normalClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _highlightedClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _pressedClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _disabledClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _selectedClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _didStart: bool,
        }
        methods {
            inst fn Awake();
            inst fn HandleInputFieldViewSelectionStateDidChange(state: crate::HMUI::InputFieldView_SelectionState);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnEnable();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
