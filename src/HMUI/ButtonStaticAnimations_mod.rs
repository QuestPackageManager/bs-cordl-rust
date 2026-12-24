use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ButtonStaticAnimations")]
cordl_type! {
    #[il2cpp("HMUI", "ButtonStaticAnimations", feature = "HMUI+ButtonStaticAnimations")]
    class ButtonStaticAnimations: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _button: __il::Gc<crate::HMUI::NoTransitionsButton>,
            pub _normalClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _highlightedClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _pressedClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _disabledClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _didStart: bool,
        }
        methods {
            inst fn Awake();
            inst fn HandleButtonSelectionStateDidChange(state: crate::HMUI::NoTransitionsButton_SelectionState);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnEnable();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
