use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ColorBlock")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ColorBlock", feature = "UnityEngine+UI+ColorBlock")]
    struct ColorBlock {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UI::ColorBlock>,
        }
        fields {
            pub m_NormalColor: crate::UnityEngine::Color,
            pub m_HighlightedColor: crate::UnityEngine::Color,
            pub m_PressedColor: crate::UnityEngine::Color,
            pub m_SelectedColor: crate::UnityEngine::Color,
            pub m_DisabledColor: crate::UnityEngine::Color,
            pub m_ColorMultiplier: f32,
            pub m_FadeDuration: f32,
        }
        methods {
            inst fn Equals_ColorBlock1(other: crate::UnityEngine::UI::ColorBlock) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_colorMultiplier() -> f32;
            inst fn get_disabledColor() -> crate::UnityEngine::Color;
            inst fn get_fadeDuration() -> f32;
            inst fn get_highlightedColor() -> crate::UnityEngine::Color;
            inst fn get_normalColor() -> crate::UnityEngine::Color;
            inst fn get_pressedColor() -> crate::UnityEngine::Color;
            inst fn get_selectedColor() -> crate::UnityEngine::Color;
            static fn op_Equality(point1: crate::UnityEngine::UI::ColorBlock, point2: crate::UnityEngine::UI::ColorBlock) -> bool;
            static fn op_Inequality(point1: crate::UnityEngine::UI::ColorBlock, point2: crate::UnityEngine::UI::ColorBlock) -> bool;
            inst fn set_colorMultiplier(value: f32);
            inst fn set_disabledColor(value: crate::UnityEngine::Color);
            inst fn set_fadeDuration(value: f32);
            inst fn set_highlightedColor(value: crate::UnityEngine::Color);
            inst fn set_normalColor(value: crate::UnityEngine::Color);
            inst fn set_pressedColor(value: crate::UnityEngine::Color);
            inst fn set_selectedColor(value: crate::UnityEngine::Color);
        }
    }
}
