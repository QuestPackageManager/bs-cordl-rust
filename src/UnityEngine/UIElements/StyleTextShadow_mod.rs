use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleTextShadow")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleTextShadow", feature = "UnityEngine+UIElements+StyleTextShadow")]
    struct StyleTextShadow {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleTextShadow>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::TextShadow>,
        }
        fields {
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
            pub m_Value: crate::UnityEngine::UIElements::TextShadow,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleTextShadow0(other: crate::UnityEngine::UIElements::StyleTextShadow) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_TextShadow0(v: crate::UnityEngine::UIElements::TextShadow) = ".ctor";
            inst fn _ctor_TextShadow_StyleKeyword2(v: crate::UnityEngine::UIElements::TextShadow, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::TextShadow;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleTextShadow, rhs: crate::UnityEngine::UIElements::StyleTextShadow) -> bool;
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleTextShadow = "op_Implicit";
            static fn op_Implicit_TextShadow1(v: crate::UnityEngine::UIElements::TextShadow) -> crate::UnityEngine::UIElements::StyleTextShadow = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::TextShadow);
        }
    }
}
