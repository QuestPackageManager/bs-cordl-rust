use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StyleSelectorHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StyleSelectorHelper", feature = "UnityEngine+UIElements+StyleSheets+StyleSelectorHelper")]
    class StyleSelectorHelper: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+StyleSheets+StyleSelectorHelper+SelectorWorkItem")]
            pub SelectorWorkItem = crate::UnityEngine::UIElements::StyleSheets::StyleSelectorHelper_SelectorWorkItem;
        }
        methods {
            static fn FastLookup(table: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>>>, matchedSelectors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::SelectorMatchRecord>>, context: __il::Gc<crate::UnityEngine::UIElements::StyleMatchingContext>, input: __il::Gc<__il::Il2CppString>, record: __il::ByRefMut<crate::UnityEngine::UIElements::StyleSheets::SelectorMatchRecord>);
            static fn FindMatches(context: __il::Gc<crate::UnityEngine::UIElements::StyleMatchingContext>, matchedSelectors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::SelectorMatchRecord>>, parentSheetIndex: i32);
            static fn MatchRightToLeft(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, complexSelector: __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>, processResult: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, crate::UnityEngine::UIElements::StyleSheets::MatchResultInfo>>) -> bool;
            static fn MatchesSelector(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, selector: __il::Gc<crate::UnityEngine::UIElements::StyleSelector>) -> crate::UnityEngine::UIElements::StyleSheets::MatchResultInfo;
            static fn TestSelectorLinkedList(currentComplexSelector: __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>, matchedSelectors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::SelectorMatchRecord>>, context: __il::Gc<crate::UnityEngine::UIElements::StyleMatchingContext>, record: __il::ByRefMut<crate::UnityEngine::UIElements::StyleSheets::SelectorMatchRecord>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StyleSelectorHelper+SelectorWorkItem"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StyleSelectorHelper/SelectorWorkItem", feature = "UnityEngine+UIElements+StyleSheets+StyleSelectorHelper+SelectorWorkItem")]
    struct StyleSelectorHelper_SelectorWorkItem {
        fields {
            pub _cordl_type: crate::UnityEngine::UIElements::StyleSheet_OrderedSelectorType,
            pub input: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(_cordl_type: crate::UnityEngine::UIElements::StyleSheet_OrderedSelectorType, input: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
