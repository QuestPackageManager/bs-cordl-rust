use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyValueMatcher")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StylePropertyValueMatcher", feature = "UnityEngine+UIElements+StyleSheets+StylePropertyValueMatcher")]
    class StylePropertyValueMatcher: crate::UnityEngine::UIElements::StyleSheets::BaseStyleMatcher {
        fields {
            pub m_Values: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue>>,
        }
        methods {
            inst fn Match(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>, values: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue>>) -> crate::UnityEngine::UIElements::StyleSheets::MatchResult;
            virtual(15) fn MatchAngle() -> bool;
            virtual(9) fn MatchColor() -> bool;
            virtual(16) fn MatchCustomIdent() -> bool;
            virtual(13) fn MatchFilterFunction() -> bool;
            virtual(6) fn MatchInteger() -> bool;
            virtual(4) fn MatchKeyword(keyword: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(7) fn MatchLength() -> bool;
            virtual(14) fn MatchMaterialPropertyValue() -> bool;
            virtual(5) fn MatchNumber(exp: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>) -> bool;
            virtual(8) fn MatchPercentage() -> bool;
            virtual(10) fn MatchResource() -> bool;
            virtual(12) fn MatchTime() -> bool;
            virtual(11) fn MatchUrl() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_current() -> crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue;
            virtual(19) fn get_isCurrentComma() -> bool;
            virtual(18) fn get_isCurrentVariable() -> bool;
            virtual(17) fn get_valueCount() -> i32;
        }
    }
}
