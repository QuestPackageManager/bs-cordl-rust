use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Label")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Label", feature = "UnityEngine+UIElements+Label")]
    class Label: crate::UnityEngine::UIElements::TextElement {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Label+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Label_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Label+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Label_UxmlTraits;
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(text: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(text: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Label+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Label/UxmlFactory", feature = "UnityEngine+UIElements+Label+UxmlFactory")]
    class Label_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Label>, __il::Gc<crate::UnityEngine::UIElements::Label_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Label+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Label/UxmlTraits", feature = "UnityEngine+UIElements+Label+UxmlTraits")]
    class Label_UxmlTraits: crate::UnityEngine::UIElements::TextElement_UxmlTraits {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
