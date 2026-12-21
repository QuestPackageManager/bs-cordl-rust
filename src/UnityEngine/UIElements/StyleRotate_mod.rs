use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleRotate")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleRotate", feature = "UnityEngine+UIElements+StyleRotate")]
    struct StyleRotate {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleRotate>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::Rotate>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::Rotate,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleRotate0(other: crate::UnityEngine::UIElements::StyleRotate) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Rotate0(v: crate::UnityEngine::UIElements::Rotate) = ".ctor";
            inst fn _ctor_Rotate_StyleKeyword2(v: crate::UnityEngine::UIElements::Rotate, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::Rotate;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleRotate, rhs: crate::UnityEngine::UIElements::StyleRotate) -> bool;
            static fn op_Implicit_Rotate1(v: crate::UnityEngine::UIElements::Rotate) -> crate::UnityEngine::UIElements::StyleRotate = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleRotate = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::Rotate);
        }
    }
}
