use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Toggle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Toggle", feature = "UnityEngine+UIElements+Toggle")]
    class Toggle: crate::UnityEngine::UIElements::BaseBoolField {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Toggle+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Toggle_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Toggle+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Toggle_UxmlTraits;
        }
        methods {
            virtual(160) fn InitLabel();
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            virtual(158) fn UpdateMixedValueContent();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Toggle+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Toggle/UxmlFactory", feature = "UnityEngine+UIElements+Toggle+UxmlFactory")]
    class Toggle_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Toggle>, __il::Gc<crate::UnityEngine::UIElements::Toggle_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Toggle+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Toggle/UxmlTraits", feature = "UnityEngine+UIElements+Toggle+UxmlTraits")]
    class Toggle_UxmlTraits: crate::UnityEngine::UIElements::BaseFieldTraits_2<bool, __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>> {
        fields {
            pub m_Text: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
