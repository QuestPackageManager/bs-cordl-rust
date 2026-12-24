use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextMeshProButton")]
cordl_type! {
    #[il2cpp("", "TextMeshProButton", feature = "TextMeshProButton")]
    class TextMeshProButton: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_button() -> __il::Gc<crate::UnityEngine::UI::Button>;
            inst fn get_text() -> __il::Gc<crate::TMPro::TextMeshProUGUI>;
        }
    }
}
