use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleTranslate")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleTranslate", feature = "UnityEngine+UIElements+StyleTranslate")]
    struct StyleTranslate {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleTranslate>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::Translate>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::Translate,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleTranslate0(other: crate::UnityEngine::UIElements::StyleTranslate) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_Translate0(v: crate::UnityEngine::UIElements::Translate) = ".ctor";
            inst fn _ctor_Translate_StyleKeyword2(v: crate::UnityEngine::UIElements::Translate, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::Translate;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleTranslate, rhs: crate::UnityEngine::UIElements::StyleTranslate) -> bool;
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleTranslate = "op_Implicit";
            static fn op_Implicit_Translate1(v: crate::UnityEngine::UIElements::Translate) -> crate::UnityEngine::UIElements::StyleTranslate = "op_Implicit";
            static fn op_Implicit_Vector3_2(v: crate::UnityEngine::Vector3) -> crate::UnityEngine::UIElements::StyleTranslate = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::Translate);
        }
    }
}
