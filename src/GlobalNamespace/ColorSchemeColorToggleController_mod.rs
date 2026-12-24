use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSchemeColorToggleController")]
cordl_type! {
    #[il2cpp("", "ColorSchemeColorToggleController", feature = "ColorSchemeColorToggleController")]
    class ColorSchemeColorToggleController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _colorGraphics: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Graphic>>>,
            pub _toggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_toggle() -> __il::Gc<crate::UnityEngine::UI::Toggle>;
            inst fn set_color(value: crate::UnityEngine::Color);
        }
    }
}
