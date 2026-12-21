use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleFont")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleFont", feature = "UnityEngine+UIElements+StyleFont")]
    struct StyleFont {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleFont>,
            crate::UnityEngine::UIElements::IStyleValue_1<__il::Gc<crate::UnityEngine::Font>>,
        }
        fields {
            pub m_Value: __il::Gc<crate::UnityEngine::Font>,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleFont0(other: crate::UnityEngine::UIElements::StyleFont) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Font0(v: __il::Gc<crate::UnityEngine::Font>) = ".ctor";
            inst fn _ctor_Font_StyleKeyword2(v: __il::Gc<crate::UnityEngine::Font>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> __il::Gc<crate::UnityEngine::Font>;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleFont, rhs: crate::UnityEngine::UIElements::StyleFont) -> bool;
            static fn op_Implicit_Font1(v: __il::Gc<crate::UnityEngine::Font>) -> crate::UnityEngine::UIElements::StyleFont = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleFont = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: __il::Gc<crate::UnityEngine::Font>);
        }
    }
}
