use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ProgressBar")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ProgressBar", feature = "UnityEngine+UIElements+ProgressBar")]
    class ProgressBar: crate::UnityEngine::UIElements::AbstractProgressBar {
        types {
            #[cfg(feature = "UnityEngine+UIElements+ProgressBar+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::ProgressBar_UxmlFactory;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ProgressBar+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ProgressBar/UxmlFactory", feature = "UnityEngine+UIElements+ProgressBar+UxmlFactory")]
    class ProgressBar_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::ProgressBar>, __il::Gc<crate::UnityEngine::UIElements::AbstractProgressBar_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
