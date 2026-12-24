use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+HoverTextController")]
cordl_type! {
    #[il2cpp("HMUI", "HoverTextController", feature = "HMUI+HoverTextController")]
    class HoverTextController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _textMesh: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _fadeInDelay: f32,
            pub _fadeInSpeed: f32,
            pub _fadeOutSpeed: f32,
            pub _isFadingOut: bool,
            pub _isFadingIn: bool,
        }
        methods {
            inst fn Awake();
            inst fn HideText();
            inst fn HideTextCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn OnApplicationFocus(hasFocus: bool);
            inst fn OnDisable();
            inst fn ShowText(text: __il::Gc<__il::Il2CppString>);
            inst fn ShowTextCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
