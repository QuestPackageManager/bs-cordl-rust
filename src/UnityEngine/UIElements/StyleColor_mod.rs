use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleColor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleColor", feature = "UnityEngine+UIElements+StyleColor")]
    struct StyleColor {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleColor>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::Color>,
        }
        fields {
            pub m_Value: crate::UnityEngine::Color,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleColor0(other: crate::UnityEngine::UIElements::StyleColor) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Color0(v: crate::UnityEngine::Color) = ".ctor";
            inst fn _ctor_Color_StyleKeyword2(v: crate::UnityEngine::Color, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::Color;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleColor, rhs: crate::UnityEngine::UIElements::StyleColor) -> bool;
            static fn op_Implicit_Color1(v: crate::UnityEngine::Color) -> crate::UnityEngine::UIElements::StyleColor = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleColor = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::Color);
        }
    }
}
