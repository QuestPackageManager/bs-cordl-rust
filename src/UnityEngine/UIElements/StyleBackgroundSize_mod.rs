use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleBackgroundSize")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleBackgroundSize", feature = "UnityEngine+UIElements+StyleBackgroundSize")]
    struct StyleBackgroundSize {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleBackgroundSize>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::BackgroundSize>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::BackgroundSize,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleBackgroundSize0(other: crate::UnityEngine::UIElements::StyleBackgroundSize) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_BackgroundSize0(v: crate::UnityEngine::UIElements::BackgroundSize) = ".ctor";
            inst fn _ctor_BackgroundSize_StyleKeyword2(v: crate::UnityEngine::UIElements::BackgroundSize, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::BackgroundSize;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleBackgroundSize, rhs: crate::UnityEngine::UIElements::StyleBackgroundSize) -> bool;
            static fn op_Implicit_BackgroundSize1(v: crate::UnityEngine::UIElements::BackgroundSize) -> crate::UnityEngine::UIElements::StyleBackgroundSize = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleBackgroundSize = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::BackgroundSize);
        }
    }
}
