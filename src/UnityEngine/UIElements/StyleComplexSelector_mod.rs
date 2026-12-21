use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleComplexSelector")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleComplexSelector", feature = "UnityEngine+UIElements+StyleComplexSelector")]
    class StyleComplexSelector: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub ancestorHashes: crate::UnityEngine::UIElements::Hashes,
            pub m_Specificity: i32,
            pub _rule_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::StyleRule>,
            pub m_isSimple: bool,
            pub m_Selectors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleSelector>>>,
            pub ruleIndex: i32,
            pub nextInTable: __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>,
            pub orderInStyleSheet: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StyleComplexSelector+PseudoStateData")]
            pub PseudoStateData = crate::UnityEngine::UIElements::StyleComplexSelector_PseudoStateData;
        }
        methods {
            inst fn CachePseudoStateMasks();
            inst fn CalculateHashes();
            ctor fn New();
            virtual(6) fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            static fn StyleSelectorPartCompare(x: crate::UnityEngine::UIElements::StyleSelectorPart, y: crate::UnityEngine::UIElements::StyleSelectorPart) -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_isSimple() -> bool;
            inst fn get_rule() -> __il::Gc<crate::UnityEngine::UIElements::StyleRule>;
            inst fn get_selectors() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleSelector>>>;
            inst fn get_specificity() -> i32;
            inst fn set_rule(value: __il::Gc<crate::UnityEngine::UIElements::StyleRule>);
            inst fn set_selectors(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleSelector>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleComplexSelector+PseudoStateData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleComplexSelector/PseudoStateData", feature = "UnityEngine+UIElements+StyleComplexSelector+PseudoStateData")]
    struct StyleComplexSelector_PseudoStateData {
        fields {
            pub state: crate::UnityEngine::UIElements::PseudoStates,
            pub negate: bool,
        }
        methods {
            inst fn _ctor(state: crate::UnityEngine::UIElements::PseudoStates, negate: bool) = ".ctor";
        }
    }
}
