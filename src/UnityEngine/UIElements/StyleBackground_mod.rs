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
            inst fn _ctor_Background_StyleKeyword7(v: crate::UnityEngine::UIElements::Background, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_Sprite1(v: __il::Gc<crate::UnityEngine::Sprite>) = ".ctor";
            inst fn _ctor_Sprite_StyleKeyword5(v: __il::Gc<crate::UnityEngine::Sprite>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword3(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_Texture2D0(v: __il::Gc<crate::UnityEngine::Texture2D>) = ".ctor";
            inst fn _ctor_Texture2D_StyleKeyword4(v: __il::Gc<crate::UnityEngine::Texture2D>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_VectorImage2(v: __il::Gc<crate::UnityEngine::UIElements::VectorImage>) = ".ctor";
            inst fn _ctor_VectorImage_StyleKeyword6(v: __il::Gc<crate::UnityEngine::UIElements::VectorImage>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::Background;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleBackground, rhs: crate::UnityEngine::UIElements::StyleBackground) -> bool;
            static fn op_Implicit(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleBackground;
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::Background);
        }
    }
}
