use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PopupWindow")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PopupWindow", feature = "UnityEngine+UIElements+PopupWindow")]
    class PopupWindow: crate::UnityEngine::UIElements::TextElement {
        fields {
            pub m_ContentContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+PopupWindow+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::PopupWindow_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+PopupWindow+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::PopupWindow_UxmlTraits;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(138) fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PopupWindow+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PopupWindow/UxmlFactory", feature = "UnityEngine+UIElements+PopupWindow+UxmlFactory")]
    class PopupWindow_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::PopupWindow>, __il::Gc<crate::UnityEngine::UIElements::PopupWindow_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PopupWindow+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PopupWindow/UxmlTraits", feature = "UnityEngine+UIElements+PopupWindow+UxmlTraits")]
    class PopupWindow_UxmlTraits: crate::UnityEngine::UIElements::TextElement_UxmlTraits {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
