use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleBackgroundPosition")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleBackgroundPosition", feature = "UnityEngine+UIElements+StyleBackgroundPosition")]
    struct StyleBackgroundPosition {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleBackgroundPosition>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::BackgroundPosition>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::BackgroundPosition,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleBackgroundPosition0(other: crate::UnityEngine::UIElements::StyleBackgroundPosition) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_BackgroundPosition0(v: crate::UnityEngine::UIElements::BackgroundPosition) = ".ctor";
            inst fn _ctor_BackgroundPosition_StyleKeyword2(v: crate::UnityEngine::UIElements::BackgroundPosition, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::BackgroundPosition;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleBackgroundPosition, rhs: crate::UnityEngine::UIElements::StyleBackgroundPosition) -> bool;
            static fn op_Implicit_BackgroundPosition1(v: crate::UnityEngine::UIElements::BackgroundPosition) -> crate::UnityEngine::UIElements::StyleBackgroundPosition = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleBackgroundPosition = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::BackgroundPosition);
        }
    }
}
