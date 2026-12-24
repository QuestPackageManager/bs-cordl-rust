use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+UIKeyboardKey")]
cordl_type! {
    #[il2cpp("HMUI", "UIKeyboardKey", feature = "HMUI+UIKeyboardKey")]
    class UIKeyboardKey: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _keyCode: crate::UnityEngine::KeyCode,
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _overrideText: __il::Gc<__il::Il2CppString>,
            pub _canBeUppercase: bool,
            pub _dontSetText: bool,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
            inst fn get_canBeUppercase() -> bool;
            inst fn get_keyCode() -> crate::UnityEngine::KeyCode;
            inst fn get_textComponent() -> __il::Gc<crate::TMPro::TextMeshProUGUI>;
        }
    }
}
