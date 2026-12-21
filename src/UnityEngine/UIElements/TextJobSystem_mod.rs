use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextJobSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextJobSystem", feature = "UnityEngine+UIElements+TextJobSystem")]
    class TextJobSystem: __il::Il2CppObject {
        fields {
            pub m_UITKTextJobSystem: __il::Gc<crate::UnityEngine::UIElements::UITKTextJobSystem>,
            pub m_ATGTextJobSystem: __il::Gc<crate::UnityEngine::UIElements::ATGTextJobSystem>,
        }
        methods {
            inst fn GenerateText(mgc: __il::Gc<__il::Il2CppObject>, textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
            ctor fn New();
            inst fn PrepareShapingBeforeLayout(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
