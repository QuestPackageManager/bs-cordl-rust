use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleTextAutoSize")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleTextAutoSize", feature = "UnityEngine+UIElements+StyleTextAutoSize")]
    struct StyleTextAutoSize {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleTextAutoSize>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::TextAutoSize>,
        }
        fields {
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
            pub m_Value: crate::UnityEngine::UIElements::TextAutoSize,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleTextAutoSize0(other: crate::UnityEngine::UIElements::StyleTextAutoSize) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_TextAutoSize0(v: crate::UnityEngine::UIElements::TextAutoSize) = ".ctor";
            inst fn _ctor_TextAutoSize_StyleKeyword2(v: crate::UnityEngine::UIElements::TextAutoSize, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::TextAutoSize;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleTextAutoSize, rhs: crate::UnityEngine::UIElements::StyleTextAutoSize) -> bool;
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleTextAutoSize = "op_Implicit";
            static fn op_Implicit_TextAutoSize1(v: crate::UnityEngine::UIElements::TextAutoSize) -> crate::UnityEngine::UIElements::StyleTextAutoSize = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::TextAutoSize);
        }
    }
}
