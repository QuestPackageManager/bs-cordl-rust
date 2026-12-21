use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleBackground")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleBackground", feature = "UnityEngine+UIElements+StyleBackground")]
    struct StyleBackground {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleBackground>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::Background>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::Background,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleBackground0(other: crate::UnityEngine::UIElements::StyleBackground) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Background0(v: crate::UnityEngine::UIElements::Background) = ".ctor";
            inst fn _ctor_Background_StyleKeyword5(v: crate::UnityEngine::UIElements::Background, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_Sprite_StyleKeyword3(v: __il::Gc<crate::UnityEngine::Sprite>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword1(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_Texture2D_StyleKeyword2(v: __il::Gc<crate::UnityEngine::Texture2D>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_VectorImage_StyleKeyword4(v: __il::Gc<crate::UnityEngine::UIElements::VectorImage>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::Background;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleBackground, rhs: crate::UnityEngine::UIElements::StyleBackground) -> bool;
            static fn op_Implicit_Background1(v: crate::UnityEngine::UIElements::Background) -> crate::UnityEngine::UIElements::StyleBackground = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleBackground = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::Background);
        }
    }
}
