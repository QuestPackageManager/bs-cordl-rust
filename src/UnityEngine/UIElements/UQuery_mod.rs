use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQuery")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQuery", feature = "UnityEngine+UIElements+UQuery")]
    class UQuery: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+UQuery+FirstQueryMatcher")]
            pub FirstQueryMatcher = crate::UnityEngine::UIElements::UQuery_FirstQueryMatcher;
            #[cfg(feature = "UnityEngine+UIElements+UQuery+IVisualPredicateWrapper")]
            IVisualPredicateWrapper = crate::UnityEngine::UIElements::UQuery_IVisualPredicateWrapper;
            #[cfg(feature = "UnityEngine+UIElements+UQuery+IsOfType_1")]
            pub IsOfType_1<T> = crate::UnityEngine::UIElements::UQuery_IsOfType_1<T>;
            #[cfg(feature = "UnityEngine+UIElements+UQuery+SingleQueryMatcher")]
            pub SingleQueryMatcher = crate::UnityEngine::UIElements::UQuery_SingleQueryMatcher;
            #[cfg(feature = "UnityEngine+UIElements+UQuery+UQueryMatcher")]
            pub UQueryMatcher = crate::UnityEngine::UIElements::UQuery_UQueryMatcher;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQuery+FirstQueryMatcher")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQuery/FirstQueryMatcher", feature = "UnityEngine+UIElements+UQuery+FirstQueryMatcher")]
    class UQuery_FirstQueryMatcher: crate::UnityEngine::UIElements::UQuery_SingleQueryMatcher {
        methods {
            virtual(8) fn CreateNew() -> __il::Gc<crate::UnityEngine::UIElements::UQuery_SingleQueryMatcher>;
            ctor fn New();
            virtual(6) fn OnRuleMatchedElement(matcher: crate::UnityEngine::UIElements::RuleMatcher, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQuery+IVisualPredicateWrapper")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQuery/IVisualPredicateWrapper", feature = "UnityEngine+UIElements+UQuery+IVisualPredicateWrapper")]
    interface UQuery_IVisualPredicateWrapper, contract = UQuery_IVisualPredicateWrapper_Methods {
        methods {
            virtual(0) fn Predicate(e: __il::Gc<__il::Il2CppObject>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQuery+IsOfType_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQuery/IsOfType`1", feature = "UnityEngine+UIElements+UQuery+IsOfType_1")]
    class UQuery_IsOfType_1<T>: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::UQuery_IVisualPredicateWrapper,
        }
        methods {
            ctor fn New();
            inst fn Predicate(e: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQuery+SingleQueryMatcher")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQuery/SingleQueryMatcher", feature = "UnityEngine+UIElements+UQuery+SingleQueryMatcher")]
    class UQuery_SingleQueryMatcher: crate::UnityEngine::UIElements::UQuery_UQueryMatcher, contract = UQuery_SingleQueryMatcher_Methods {
        fields {
            pub _match_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        methods {
            abstract(8) fn CreateNew() -> __il::Gc<crate::UnityEngine::UIElements::UQuery_SingleQueryMatcher>;
            inst fn IsInUse() -> bool;
            ctor fn New();
            virtual(7) fn Run(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, matchers: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::RuleMatcher>>);
            inst fn _ctor() = ".ctor";
            inst fn get_match() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn set_match(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQuery+UQueryMatcher")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQuery/UQueryMatcher", feature = "UnityEngine+UIElements+UQuery+UQueryMatcher")]
    class UQuery_UQueryMatcher: crate::UnityEngine::UIElements::StyleSheets::HierarchyTraversal, contract = UQuery_UQueryMatcher_Methods {
        fields {
            pub m_Matchers: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::RuleMatcher>>,
        }
        methods {
            ctor fn New();
            static fn NoProcessResult(e: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, i: crate::UnityEngine::UIElements::StyleSheets::MatchResultInfo);
            virtual(6) fn OnRuleMatchedElement(matcher: crate::UnityEngine::UIElements::RuleMatcher, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            virtual(7) fn Run(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, matchers: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::RuleMatcher>>);
            virtual(4) fn Traverse(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(5) fn TraverseRecursive(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, depth: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
