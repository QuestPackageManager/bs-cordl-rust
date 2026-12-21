use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeStyleUpdaterTraversal")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeStyleUpdaterTraversal", feature = "UnityEngine+UIElements+VisualTreeStyleUpdaterTraversal")]
    class VisualTreeStyleUpdaterTraversal: crate::UnityEngine::UIElements::StyleSheets::HierarchyTraversal {
        fields {
            pub m_ProcessVarContext: __il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>,
            pub m_UpdateList: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_ParentList: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_TempMatchResults: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::SelectorMatchRecord>>,
            pub _currentPixelsPerPoint_k__BackingField: f32,
            pub m_StyleMatchingContext: __il::Gc<crate::UnityEngine::UIElements::StyleMatchingContext>,
            pub m_StylePropertyReader: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::StylePropertyReader>,
            pub _currentPanel_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>,
            pub m_AnimatedProperties: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId>>,
        }
        methods {
            inst fn AddChangedElement(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            inst fn CancelAnimationsWithNoTransitionProperty(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, newStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
            inst fn Clear();
            inst fn ForceUpdateTransitions(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            ctor fn New();
            static fn OnProcessMatchResult(current: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, info: crate::UnityEngine::UIElements::StyleSheets::MatchResultInfo);
            inst fn PrepareTraversal(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, pixelsPerPoint: f32);
            inst fn ProcessMatchedRules(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, matchingSelectors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::SelectorMatchRecord>>) -> crate::UnityEngine::UIElements::ComputedStyle;
            inst fn ProcessMatchedVariables(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, rule: __il::Gc<crate::UnityEngine::UIElements::StyleRule>);
            inst fn ProcessTransitions(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, oldStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, newStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
            inst fn PropagateToChildren(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn PropagateToParents(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn ShouldSkipElement(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            virtual(5) fn TraverseRecursive(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, depth: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_currentPanel() -> __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>;
            inst fn get_currentPixelsPerPoint() -> f32;
            inst fn set_currentPanel(value: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn set_currentPixelsPerPoint(value: f32);
        }
    }
}
