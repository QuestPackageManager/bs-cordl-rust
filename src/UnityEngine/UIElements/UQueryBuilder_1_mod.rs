use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UQueryBuilder_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UQueryBuilder`1", feature = "UnityEngine+UIElements+UQueryBuilder_1")]
    struct UQueryBuilder_1<T> {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::UQueryBuilder_1<T>>,
        }
        fields {
            pub m_StyleSelectors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSelector>>>,
            pub m_Parts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSelectorPart>>,
            pub m_Element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Matchers: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::RuleMatcher>>,
            pub m_Relationship: crate::UnityEngine::UIElements::StyleSelectorRelationship,
            pub pseudoStatesMask: i32,
            pub negatedPseudoStatesMask: i32,
        }
        methods {
            inst fn AddClass(c: __il::Gc<__il::Il2CppString>);
            inst fn AddClasses(classes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn AddName(id: __il::Gc<__il::Il2CppString>);
            inst fn AddPseudoStatesRuleIfNecessasy();
            inst fn AddRelationship<T2>(relationship: crate::UnityEngine::UIElements::StyleSelectorRelationship) -> crate::UnityEngine::UIElements::UQueryBuilder_1<T2>;
            inst fn AddType<T2>();
            inst fn Build() -> crate::UnityEngine::UIElements::UQueryState_1<T>;
            inst fn Class(classname: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::UQueryBuilder_1<T>;
            inst fn CurrentSelectorEmpty() -> bool;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_UQueryBuilder_1_0(other: crate::UnityEngine::UIElements::UQueryBuilder_1<T>) -> bool = "Equals";
            inst fn FinishCurrentSelector();
            inst fn FinishSelector();
            inst fn ForEach(funcCall: __il::Gc<crate::System::Action_1<T>>);
            virtual(2) fn GetHashCode() -> i32;
            inst fn Name(id: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::UQueryBuilder_1<T>;
            inst fn OfType_Il2CppArray0<T2>(name: __il::Gc<__il::Il2CppString>, classes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> crate::UnityEngine::UIElements::UQueryBuilder_1<T2> = "OfType";
            inst fn OfType_Il2CppString1<T2>(name: __il::Gc<__il::Il2CppString>, className: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::UQueryBuilder_1<T2> = "OfType";
            inst fn SingleBaseType() -> crate::UnityEngine::UIElements::UQueryBuilder_1<T>;
            inst fn ToList() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            inst fn _ctor(visualElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = ".ctor";
            inst fn get_parts() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSelectorPart>>;
            inst fn get_styleSelectors() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSelector>>>;
        }
    }
}
