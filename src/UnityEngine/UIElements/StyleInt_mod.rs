use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleInt")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleInt", feature = "UnityEngine+UIElements+StyleInt")]
    struct StyleInt {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleInt>,
            crate::UnityEngine::UIElements::IStyleValue_1<i32>,
        }
        fields {
            pub m_Value: i32,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleInt0(other: crate::UnityEngine::UIElements::StyleInt) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_i32_0(v: i32) = ".ctor";
            inst fn _ctor_i32_StyleKeyword2(v: i32, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> i32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleInt, rhs: crate::UnityEngine::UIElements::StyleInt) -> bool;
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleInt = "op_Implicit";
            static fn op_Implicit_i32_1(v: i32) -> crate::UnityEngine::UIElements::StyleInt = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: i32);
        }
    }
}
