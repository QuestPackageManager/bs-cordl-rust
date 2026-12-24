use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextButton")]
cordl_type! {
    #[il2cpp("", "TextButton", feature = "TextButton")]
    class TextButton: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::UnityEngine::UI::Text>,
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_button() -> __il::Gc<crate::UnityEngine::UI::Button>;
            inst fn get_text() -> __il::Gc<crate::UnityEngine::UI::Text>;
        }
    }
}
