use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleScale")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleScale", feature = "UnityEngine+UIElements+StyleScale")]
    struct StyleScale {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleScale>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::Scale>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::Scale,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleScale0(other: crate::UnityEngine::UIElements::StyleScale) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Scale0(v: crate::UnityEngine::UIElements::Scale) = ".ctor";
            inst fn _ctor_Scale_StyleKeyword2(v: crate::UnityEngine::UIElements::Scale, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::Scale;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleScale, rhs: crate::UnityEngine::UIElements::StyleScale) -> bool;
            static fn op_Implicit_Scale1(v: crate::UnityEngine::UIElements::Scale) -> crate::UnityEngine::UIElements::StyleScale = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleScale = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::Scale);
        }
    }
}
