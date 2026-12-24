use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+BaseStyleMatcher")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "BaseStyleMatcher", feature = "UnityEngine+UIElements+StyleSheets+BaseStyleMatcher")]
    class BaseStyleMatcher: __il::Il2CppObject, contract = BaseStyleMatcher_Methods {
        fields {
            pub m_ContextStack: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::UIElements::StyleSheets::BaseStyleMatcher_MatchContext>>,
            pub m_CurrentContext: crate::UnityEngine::UIElements::StyleSheets::BaseStyleMatcher_MatchContext,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StyleSheets+BaseStyleMatcher+MatchContext")]
            pub MatchContext = crate::UnityEngine::UIElements::StyleSheets::BaseStyleMatcher_MatchContext;
        }
        methods {
            inst fn DropContext();
            inst fn Initialize();
            inst fn Match(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            inst fn MatchAndAnd(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            abstract(15) fn MatchAngle() -> bool;
            abstract(9) fn MatchColor() -> bool;
            inst fn MatchCombinator(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            abstract(16) fn MatchCustomIdent() -> bool;
            inst fn MatchDataType(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            inst fn MatchExpression(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            inst fn MatchExpressionWithMultiplier(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            abstract(13) fn MatchFilterFunction() -> bool;
            inst fn MatchGroup(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            abstract(6) fn MatchInteger() -> bool;
            inst fn MatchJuxtaposition(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            abstract(4) fn MatchKeyword(keyword: __il::Gc<__il::Il2CppString>) -> bool;
            abstract(7) fn MatchLength() -> bool;
            inst fn MatchMany(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> i32;
            inst fn MatchManyByOrder(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>, matchOrder: __il::Gc<__il::Il2CppObject>) -> i32;
            abstract(14) fn MatchMaterialPropertyValue() -> bool;
            abstract(5) fn MatchNumber(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            inst fn MatchOr(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            inst fn MatchOrOr(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            abstract(8) fn MatchPercentage() -> bool;
            abstract(10) fn MatchResource() -> bool;
            abstract(12) fn MatchTime() -> bool;
            abstract(11) fn MatchUrl() -> bool;
            inst fn MoveNext();
            ctor fn New();
            inst fn RestoreContext();
            inst fn SaveContext();
            inst fn _ctor() = ".ctor";
            inst fn get_currentIndex() -> i32;
            inst fn get_hasCurrent() -> bool;
            abstract(19) fn get_isCurrentComma() -> bool;
            abstract(18) fn get_isCurrentVariable() -> bool;
            inst fn get_matchedVariableCount() -> i32;
            abstract(17) fn get_valueCount() -> i32;
            inst fn set_currentIndex(value: i32);
            inst fn set_matchedVariableCount(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+BaseStyleMatcher+MatchContext")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "BaseStyleMatcher/MatchContext", feature = "UnityEngine+UIElements+StyleSheets+BaseStyleMatcher+MatchContext")]
    struct BaseStyleMatcher_MatchContext {
        fields {
            pub valueIndex: i32,
            pub matchedVariableCount: i32,
        }
    }
}
