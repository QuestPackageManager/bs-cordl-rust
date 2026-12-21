use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleFontDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleFontDefinition", feature = "UnityEngine+UIElements+StyleFontDefinition")]
    struct StyleFontDefinition {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleFontDefinition>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::FontDefinition>,
        }
        fields {
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
            pub m_Value: crate::UnityEngine::UIElements::FontDefinition,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleFontDefinition0(other: crate::UnityEngine::UIElements::StyleFontDefinition) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor_Font2(f: __il::Gc<crate::UnityEngine::Font>) = ".ctor";
            inst fn _ctor_FontAsset1(f: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>) = ".ctor";
            inst fn _ctor_FontAsset_StyleKeyword5(f: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_FontDefinition0(f: crate::UnityEngine::UIElements::FontDefinition) = ".ctor";
            inst fn _ctor_FontDefinition_StyleKeyword7(f: crate::UnityEngine::UIElements::FontDefinition, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_Font_StyleKeyword6(f: __il::Gc<crate::UnityEngine::Font>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_Il2CppObject_StyleKeyword4(obj: __il::Gc<__il::Il2CppObject>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword3(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::FontDefinition;
            static fn op_Implicit_FontDefinition1(f: crate::UnityEngine::UIElements::FontDefinition) -> crate::UnityEngine::UIElements::StyleFontDefinition = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleFontDefinition = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::FontDefinition);
        }
    }
}
