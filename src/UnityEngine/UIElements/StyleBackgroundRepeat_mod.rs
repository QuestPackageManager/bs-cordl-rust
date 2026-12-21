use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleBackgroundRepeat")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleBackgroundRepeat", feature = "UnityEngine+UIElements+StyleBackgroundRepeat")]
    struct StyleBackgroundRepeat {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleBackgroundRepeat>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::BackgroundRepeat>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::BackgroundRepeat,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleBackgroundRepeat0(other: crate::UnityEngine::UIElements::StyleBackgroundRepeat) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_BackgroundRepeat0(v: crate::UnityEngine::UIElements::BackgroundRepeat) = ".ctor";
            inst fn _ctor_BackgroundRepeat_StyleKeyword2(v: crate::UnityEngine::UIElements::BackgroundRepeat, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::BackgroundRepeat;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleBackgroundRepeat, rhs: crate::UnityEngine::UIElements::StyleBackgroundRepeat) -> bool;
            static fn op_Implicit_BackgroundRepeat1(v: crate::UnityEngine::UIElements::BackgroundRepeat) -> crate::UnityEngine::UIElements::StyleBackgroundRepeat = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleBackgroundRepeat = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::BackgroundRepeat);
        }
    }
}
