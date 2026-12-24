use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+AnimatedSwitchView")]
cordl_type! {
    #[il2cpp("HMUI", "AnimatedSwitchView", feature = "HMUI+AnimatedSwitchView")]
    class AnimatedSwitchView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _knobRectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _backgroundImage: __il::Gc<crate::HMUI::ImageView>,
            pub _knobImage: __il::Gc<crate::HMUI::ImageView>,
            pub _onText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _offText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _switchAnimationSmooth: f32,
            pub _disableAnimationDuration: f32,
            pub _highlightAnimationDuration: f32,
            pub _horizontalStretchAmount: f32,
            pub _verticalStretchAmount: f32,
            pub _onColors: __il::Gc<crate::HMUI::AnimatedSwitchView_ColorBlock>,
            pub _offColors: __il::Gc<crate::HMUI::AnimatedSwitchView_ColorBlock>,
            pub _onHighlightedColors: __il::Gc<crate::HMUI::AnimatedSwitchView_ColorBlock>,
            pub _offHighlightedColors: __il::Gc<crate::HMUI::AnimatedSwitchView_ColorBlock>,
            pub _disabledColors: __il::Gc<crate::HMUI::AnimatedSwitchView_ColorBlock>,
            pub _animationState: crate::HMUI::AnimatedSwitchView_AnimationState,
            pub _switchAmount: f32,
            pub _highlightAmount: f32,
            pub _disabledAmount: f32,
            pub _originalKnobWidth: f32,
            pub _originalKnobHeight: f32,
            pub _toggle: __il::Gc<crate::HMUI::ToggleWithCallbacks>,
        }
        types {
            #[cfg(feature = "HMUI+AnimatedSwitchView+AnimationState")]
            pub AnimationState = crate::HMUI::AnimatedSwitchView_AnimationState;
            #[cfg(feature = "HMUI+AnimatedSwitchView+ColorBlock")]
            pub ColorBlock = crate::HMUI::AnimatedSwitchView_ColorBlock;
            #[cfg(feature = "HMUI+AnimatedSwitchView+GetColorDelegate")]
            pub GetColorDelegate = crate::HMUI::AnimatedSwitchView_GetColorDelegate;
        }
        methods {
            inst fn Awake();
            inst fn HandleOnValueChanged(value: bool);
            inst fn HandleStateDidChange(selectionState: crate::HMUI::ToggleWithCallbacks_SelectionState);
            inst fn LerpColor(switchAmount: f32, highlightAmount: f32, disabledAmount: f32, getColorDelegate: __il::Gc<crate::HMUI::AnimatedSwitchView_GetColorDelegate>) -> crate::UnityEngine::Color;
            inst fn LerpColors(switchAmount: f32, highlightAmount: f32, disabledAmount: f32);
            inst fn LerpPosition(switchAmount: f32);
            inst fn LerpStretch(switchAmount: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+AnimatedSwitchView+AnimationState")]
cordl_type! {
    #[il2cpp("HMUI", "AnimatedSwitchView/AnimationState")]
    enum AnimatedSwitchView_AnimationState: i32 {
        DisablingOff = 32i32,
        DisablingOn = 16i32,
        HighlightingOff = 8i32,
        HighlightingOn = 4i32,
        Idle = 0i32,
        SwitchingOff = 2i32,
        SwitchingOn = 1i32,
    }
}
#[cfg(feature = "cordl_class_HMUI+AnimatedSwitchView+ColorBlock")]
cordl_type! {
    #[il2cpp("HMUI", "AnimatedSwitchView/ColorBlock", feature = "HMUI+AnimatedSwitchView+ColorBlock")]
    class AnimatedSwitchView_ColorBlock: __il::Il2CppObject {
        fields {
            pub knobColor: crate::UnityEngine::Color,
            pub knobColor0: crate::UnityEngine::Color,
            pub knobColor1: crate::UnityEngine::Color,
            pub backgroundColor: crate::UnityEngine::Color,
            pub backgroundColor0: crate::UnityEngine::Color,
            pub backgroundColor1: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+AnimatedSwitchView+GetColorDelegate")]
cordl_type! {
    #[il2cpp("HMUI", "AnimatedSwitchView/GetColorDelegate", feature = "HMUI+AnimatedSwitchView+GetColorDelegate")]
    class AnimatedSwitchView_GetColorDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(colorBlock: __il::Gc<crate::HMUI::AnimatedSwitchView_ColorBlock>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::UnityEngine::Color;
            virtual(13) fn Invoke(colorBlock: __il::Gc<crate::HMUI::AnimatedSwitchView_ColorBlock>) -> crate::UnityEngine::Color;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
