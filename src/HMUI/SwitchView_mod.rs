use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+SwitchView")]
cordl_type! {
    #[il2cpp("HMUI", "SwitchView", feature = "HMUI+SwitchView")]
    class SwitchView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _animationType: crate::HMUI::SwitchView_AnimationType,
            pub _normalAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _highlightedAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _pressedAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _disabledAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _onAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _offAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _selectedAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _selectedAndHighlightedAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _toggle: __il::Gc<crate::HMUI::ToggleWithCallbacks>,
        }
        types {
            #[cfg(feature = "HMUI+SwitchView+AnimationType")]
            pub AnimationType = crate::HMUI::SwitchView_AnimationType;
        }
        methods {
            inst fn Awake();
            inst fn HandleOnValueChanged(value: bool);
            inst fn HandleStateDidChange(value: crate::HMUI::ToggleWithCallbacks_SelectionState);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RefreshVisuals();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+SwitchView+AnimationType")]
cordl_type! {
    #[il2cpp("HMUI", "SwitchView/AnimationType")]
    enum SwitchView_AnimationType: i32 {
        OnOff = 0i32,
        SelectedState = 1i32,
    }
}
