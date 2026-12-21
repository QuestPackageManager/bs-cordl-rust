use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleTransformOrigin")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleTransformOrigin", feature = "UnityEngine+UIElements+StyleTransformOrigin")]
    struct StyleTransformOrigin {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleTransformOrigin>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::TransformOrigin>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::TransformOrigin,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleTransformOrigin0(other: crate::UnityEngine::UIElements::StyleTransformOrigin) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_TransformOrigin0(v: crate::UnityEngine::UIElements::TransformOrigin) = ".ctor";
            inst fn _ctor_TransformOrigin_StyleKeyword2(v: crate::UnityEngine::UIElements::TransformOrigin, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::TransformOrigin;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleTransformOrigin, rhs: crate::UnityEngine::UIElements::StyleTransformOrigin) -> bool;
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleTransformOrigin = "op_Implicit";
            static fn op_Implicit_TransformOrigin1(v: crate::UnityEngine::UIElements::TransformOrigin) -> crate::UnityEngine::UIElements::StyleTransformOrigin = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::TransformOrigin);
        }
    }
}
