use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQueryState_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQueryState`1", feature = "UnityEngine+UIElements+UQueryState_1")]
    struct UQueryState_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::UQueryState_1<T>>,
        }
        fields {
            pub m_Element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Matchers: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::RuleMatcher>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UQueryState_1+ActionQueryMatcher")]
            pub ActionQueryMatcher = crate::UnityEngine::UIElements::UQueryState_1_ActionQueryMatcher<T>;
            #[cfg(feature = "UnityEngine+UIElements+UQueryState_1+Enumerator")]
            pub Enumerator = crate::UnityEngine::UIElements::UQueryState_1_Enumerator<T>;
            #[cfg(feature = "UnityEngine+UIElements+UQueryState_1+ListQueryMatcher_1")]
            pub ListQueryMatcher_1<TElement> = crate::UnityEngine::UIElements::UQueryState_1_ListQueryMatcher_1<T, TElement>;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_UQueryState_1_0(other: crate::UnityEngine::UIElements::UQueryState_1<T>) -> bool = "Equals";
            inst fn First() -> T;
            inst fn ForEach(funcCall: __il::Gc<crate::System::Action_1<T>>);
            inst fn GetEnumerator() -> crate::UnityEngine::UIElements::UQueryState_1_Enumerator<T>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn RebuildOn(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> crate::UnityEngine::UIElements::UQueryState_1<T>;
            inst fn Single(matcher: __il::Gc<crate::UnityEngine::UIElements::UQuery_SingleQueryMatcher>) -> T;
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToList_1() -> __il::Gc<crate::System::Collections::Generic::List_1<T>> = "ToList";
            inst fn ToList_List_1_0(results: __il::Gc<crate::System::Collections::Generic::List_1<T>>) = "ToList";
            inst fn _ctor(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, matchers: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::RuleMatcher>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQueryState_1+ActionQueryMatcher")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQueryState`1/ActionQueryMatcher", feature = "UnityEngine+UIElements+UQueryState_1+ActionQueryMatcher")]
    class UQueryState_1_ActionQueryMatcher<T>: crate::UnityEngine::UIElements::UQuery_UQueryMatcher {
        fields {
            pub _callBack_k__BackingField: __il::Gc<crate::System::Action_1<T>>,
        }
        methods {
            ctor fn New();
            virtual(6) fn OnRuleMatchedElement(matcher: crate::UnityEngine::UIElements::RuleMatcher, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_callBack() -> __il::Gc<crate::System::Action_1<T>>;
            inst fn set_callBack(value: __il::Gc<crate::System::Action_1<T>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQueryState_1+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQueryState`1/Enumerator", feature = "UnityEngine+UIElements+UQueryState_1+Enumerator")]
    struct UQueryState_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub iterationList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub currentIndex: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(queryState: crate::UnityEngine::UIElements::UQueryState_1<T>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQueryState_1+ListQueryMatcher_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQueryState`1/ListQueryMatcher`1", feature = "UnityEngine+UIElements+UQueryState_1+ListQueryMatcher_1")]
    class UQueryState_1_ListQueryMatcher_1<T, TElement>: crate::UnityEngine::UIElements::UQuery_UQueryMatcher {
        fields {
            pub _matches_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<TElement>>,
        }
        methods {
            ctor fn New();
            virtual(6) fn OnRuleMatchedElement(matcher: crate::UnityEngine::UIElements::RuleMatcher, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_matches() -> __il::Gc<crate::System::Collections::Generic::List_1<TElement>>;
            inst fn set_matches(value: __il::Gc<crate::System::Collections::Generic::List_1<TElement>>);
        }
    }
}
