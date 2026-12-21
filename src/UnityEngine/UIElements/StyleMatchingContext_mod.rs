use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleMatchingContext")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleMatchingContext", feature = "UnityEngine+UIElements+StyleMatchingContext")]
    class StyleMatchingContext: __il::Il2CppObject {
        fields {
            pub m_StyleSheetStack: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheet>>>,
            pub variableContext: __il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>,
            pub currentElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub processResult: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, crate::UnityEngine::UIElements::StyleSheets::MatchResultInfo>>,
            pub ancestorFilter: __il::Gc<crate::UnityEngine::UIElements::AncestorFilter>,
        }
        methods {
            inst fn AddStyleSheet(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>);
            inst fn GetStyleSheetAt(index: i32) -> __il::Gc<crate::UnityEngine::UIElements::StyleSheet>;
            ctor fn New(processResult: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, crate::UnityEngine::UIElements::StyleSheets::MatchResultInfo>>);
            inst fn RemoveStyleSheetRange(index: i32, count: i32);
            inst fn _ctor(processResult: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, crate::UnityEngine::UIElements::StyleSheets::MatchResultInfo>>) = ".ctor";
            inst fn get_styleSheetCount() -> i32;
        }
    }
}
