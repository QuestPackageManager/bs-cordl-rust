use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSelector")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleSelector", feature = "UnityEngine+UIElements+StyleSelector")]
    class StyleSelector: __il::Il2CppObject {
        fields {
            pub m_Parts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSelectorPart>>,
            pub m_PreviousRelationship: crate::UnityEngine::UIElements::StyleSelectorRelationship,
            pub pseudoStateMask: i32,
            pub negatedPseudoStateMask: i32,
        }
        consts {
            InvalidPseudoStateMask: i32 = -1i32;
        }
        methods {
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_parts() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSelectorPart>>;
            inst fn get_previousRelationship() -> crate::UnityEngine::UIElements::StyleSelectorRelationship;
            inst fn set_parts(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSelectorPart>>);
            inst fn set_previousRelationship(value: crate::UnityEngine::UIElements::StyleSelectorRelationship);
        }
    }
}
