use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleRatio")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleRatio", feature = "UnityEngine+UIElements+StyleRatio")]
    struct StyleRatio {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleRatio>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::Ratio>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::Ratio,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            static fn Auto() -> crate::UnityEngine::UIElements::StyleRatio;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleRatio0(other: crate::UnityEngine::UIElements::StyleRatio) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsAuto() -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Ratio0(value: crate::UnityEngine::UIElements::Ratio) = ".ctor";
            inst fn _ctor_Ratio_StyleKeyword2(value: crate::UnityEngine::UIElements::Ratio, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::Ratio;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleRatio, rhs: crate::UnityEngine::UIElements::StyleRatio) -> bool;
            static fn op_Implicit_Ratio1(value: crate::UnityEngine::UIElements::Ratio) -> crate::UnityEngine::UIElements::StyleRatio = "op_Implicit";
            static fn op_Implicit_StyleKeyword3(value: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleRatio = "op_Implicit";
            static fn op_Implicit_StyleRatio2(value: crate::UnityEngine::UIElements::StyleRatio) -> crate::UnityEngine::UIElements::Ratio = "op_Implicit";
            static fn op_Implicit_f32_0(value: f32) -> crate::UnityEngine::UIElements::StyleRatio = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::Ratio);
        }
    }
}
