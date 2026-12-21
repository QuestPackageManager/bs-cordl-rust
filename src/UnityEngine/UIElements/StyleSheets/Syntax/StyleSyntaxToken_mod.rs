use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+Syntax+StyleSyntaxToken")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets.Syntax", "StyleSyntaxToken", feature = "UnityEngine+UIElements+StyleSheets+Syntax+StyleSyntaxToken")]
    struct StyleSyntaxToken {
        fields {
            pub _cordl_type: crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenType,
            pub text: __il::Gc<__il::Il2CppString>,
            pub number: f32,
        }
        methods {
            inst fn _ctor_Il2CppString1(_cordl_type: crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenType, text: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_StyleSyntaxTokenType0(t: crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenType) = ".ctor";
            inst fn _ctor_f32_2(_cordl_type: crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenType, number: f32) = ".ctor";
        }
    }
}
