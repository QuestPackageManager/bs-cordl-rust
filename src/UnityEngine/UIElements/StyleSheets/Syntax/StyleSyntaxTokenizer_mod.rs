use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+Syntax+StyleSyntaxTokenizer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets.Syntax", "StyleSyntaxTokenizer", feature = "UnityEngine+UIElements+StyleSheets+Syntax+StyleSyntaxTokenizer")]
    class StyleSyntaxTokenizer: __il::Il2CppObject {
        fields {
            pub m_Tokens: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxToken>>,
            pub m_CurrentTokenIndex: i32,
        }
        methods {
            static fn GlobCharacter(s: __il::Gc<__il::Il2CppString>, index: i32, c: __il::Il2CppChar) -> i32;
            static fn IsNextCharacter(s: __il::Gc<__il::Il2CppString>, index: i32, c: __il::Il2CppChar) -> bool;
            static fn IsNextLetterOrDash(s: __il::Gc<__il::Il2CppString>, index: i32) -> bool;
            static fn IsNextNumber(s: __il::Gc<__il::Il2CppString>, index: i32) -> bool;
            inst fn MoveNext() -> crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxToken;
            ctor fn New();
            inst fn PeekNext() -> crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxToken;
            inst fn Tokenize(syntax: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn get_current() -> crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxToken;
        }
    }
}
