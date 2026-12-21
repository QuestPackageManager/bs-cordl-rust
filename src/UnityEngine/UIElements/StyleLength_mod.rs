use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleLength")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleLength", feature = "UnityEngine+UIElements+StyleLength")]
    struct StyleLength {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleLength>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::Length>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::Length,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleLength0(other: crate::UnityEngine::UIElements::StyleLength) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Length1(v: crate::UnityEngine::UIElements::Length) = ".ctor";
            inst fn _ctor_Length_StyleKeyword3(v: crate::UnityEngine::UIElements::Length, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword2(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_f32_0(v: f32) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::Length;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleLength, rhs: crate::UnityEngine::UIElements::StyleLength) -> bool;
            static fn op_Implicit_Length2(v: crate::UnityEngine::UIElements::Length) -> crate::UnityEngine::UIElements::StyleLength = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleLength = "op_Implicit";
            static fn op_Implicit_f32_1(v: f32) -> crate::UnityEngine::UIElements::StyleLength = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::Length);
        }
    }
}
