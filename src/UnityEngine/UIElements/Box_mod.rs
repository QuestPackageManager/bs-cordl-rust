use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Box")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Box", feature = "UnityEngine+UIElements+Box")]
    class Box: crate::UnityEngine::UIElements::VisualElement {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Box+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Box_UxmlFactory;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Box+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Box/UxmlFactory", feature = "UnityEngine+UIElements+Box+UxmlFactory")]
    class Box_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_1<__il::Gc<crate::UnityEngine::UIElements::Box>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
