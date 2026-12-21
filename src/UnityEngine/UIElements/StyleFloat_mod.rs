use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleFloat")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleFloat", feature = "UnityEngine+UIElements+StyleFloat")]
    struct StyleFloat {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleFloat>,
            crate::UnityEngine::UIElements::IStyleValue_1<f32>,
        }
        fields {
            pub m_Value: f32,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleFloat0(other: crate::UnityEngine::UIElements::StyleFloat) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_f32_0(v: f32) = ".ctor";
            inst fn _ctor_f32_StyleKeyword2(v: f32, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> f32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleFloat, rhs: crate::UnityEngine::UIElements::StyleFloat) -> bool;
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleFloat = "op_Implicit";
            static fn op_Implicit_f32_1(v: f32) -> crate::UnityEngine::UIElements::StyleFloat = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: f32);
        }
    }
}
