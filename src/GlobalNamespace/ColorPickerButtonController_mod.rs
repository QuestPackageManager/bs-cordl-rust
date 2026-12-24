use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorPickerButtonController")]
cordl_type! {
    #[il2cpp("", "ColorPickerButtonController", feature = "ColorPickerButtonController")]
    class ColorPickerButtonController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _colorImage: __il::Gc<crate::UnityEngine::UI::Image>,
        }
        methods {
            ctor fn New();
            inst fn SetColor(color: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
            inst fn get_button() -> __il::Gc<crate::UnityEngine::UI::Button>;
        }
    }
}
