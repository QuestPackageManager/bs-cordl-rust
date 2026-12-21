use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+Syntax+StyleSyntaxParser")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets.Syntax", "StyleSyntaxParser", feature = "UnityEngine+UIElements+StyleSheets+Syntax+StyleSyntaxParser")]
    class StyleSyntaxParser: __il::Il2CppObject {
        fields {
            pub m_ProcessExpressionList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>>>,
            pub m_ExpressionStack: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>>>,
            pub m_CombinatorStack: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionCombinator>>,
            pub m_ParsedExpressionCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>>>,
        }
        methods {
            static fn EatSpace(tokenizer: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenizer>);
            static fn IsCombinator(token: crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxToken) -> bool;
            static fn IsExpressionEnd(token: crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxToken) -> bool;
            static fn IsMultiplier(token: crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxToken) -> bool;
            ctor fn New();
            inst fn Parse(syntax: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>;
            inst fn ParseCombinatorType(tokenizer: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenizer>) -> crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionCombinator;
            inst fn ParseDataType(tokenizer: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenizer>) -> __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>;
            inst fn ParseExpression(tokenizer: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenizer>) -> __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>;
            inst fn ParseGroup(tokenizer: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenizer>) -> __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>;
            inst fn ParseLimits(tokenizer: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenizer>, min: __il::ByRefMut<f32>, max: __il::ByRefMut<f32>);
            inst fn ParseMultiplier(tokenizer: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenizer>, multiplier: __il::ByRefMut<crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionMultiplier>);
            inst fn ParseNonTerminalValue(syntax: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>;
            inst fn ParseProperty(tokenizer: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenizer>) -> __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>;
            inst fn ParseRanges(tokenizer: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenizer>, min: __il::ByRefMut<i32>, max: __il::ByRefMut<i32>);
            inst fn ParseTerm(tokenizer: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::StyleSyntaxTokenizer>) -> __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>;
            inst fn ProcessCombinatorStack();
            inst fn _ctor() = ".ctor";
        }
    }
}
