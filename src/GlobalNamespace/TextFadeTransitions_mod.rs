use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextFadeTransitions")]
cordl_type! {
    #[il2cpp("", "TextFadeTransitions", feature = "TextFadeTransitions")]
    class TextFadeTransitions: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _textLabel: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _canvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _fadeDuration: f32,
            pub _state: crate::GlobalNamespace::TextFadeTransitions_State,
            pub _nextText: __il::Gc<__il::Il2CppString>,
            pub _fade: f32,
            pub _delay: f32,
        }
        types {
            #[cfg(feature = "TextFadeTransitions+State")]
            pub State = crate::GlobalNamespace::TextFadeTransitions_State;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn RefreshState();
            inst fn RefreshTextAlpha();
            inst fn ShowText(text: __il::Gc<__il::Il2CppString>, delay: f32);
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TextFadeTransitions+State")]
cordl_type! {
    #[il2cpp("", "TextFadeTransitions/State")]
    enum TextFadeTransitions_State: i32 {
        FadingIn = 2i32,
        FadingOut = 1i32,
        NotInTransition = 0i32,
    }
}
