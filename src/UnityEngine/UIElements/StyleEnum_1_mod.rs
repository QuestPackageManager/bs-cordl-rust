use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleEnum_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleEnum`1", feature = "UnityEngine+UIElements+StyleEnum_1")]
    struct StyleEnum_1<T> {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleEnum_1<T>>,
            crate::UnityEngine::UIElements::IStyleValue_1<T>,
        }
        fields {
            pub m_Value: T,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleEnum_1_0(other: crate::UnityEngine::UIElements::StyleEnum_1<T>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_T0(v: T) = ".ctor";
            inst fn _ctor_T_StyleKeyword2(v: T, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> T;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleEnum_1<T>, rhs: crate::UnityEngine::UIElements::StyleEnum_1<T>) -> bool;
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleEnum_1<T> = "op_Implicit";
            static fn op_Implicit_T1(v: T) -> crate::UnityEngine::UIElements::StyleEnum_1<T> = "op_Implicit";
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::StyleEnum_1<T>, rhs: crate::UnityEngine::UIElements::StyleEnum_1<T>) -> bool;
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: T);
        }
    }
}
