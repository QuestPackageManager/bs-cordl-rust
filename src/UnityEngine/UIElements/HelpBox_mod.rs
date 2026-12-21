use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+HelpBox")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "HelpBox", feature = "UnityEngine+UIElements+HelpBox")]
    class HelpBox: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub m_HelpBoxMessageType: crate::UnityEngine::UIElements::HelpBoxMessageType,
            pub m_Icon: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_IconClass: __il::Gc<__il::Il2CppString>,
            pub m_Label: __il::Gc<crate::UnityEngine::UIElements::Label>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+HelpBox+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::HelpBox_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+HelpBox+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::HelpBox_UxmlTraits;
        }
        methods {
            inst fn GetIconClass(messageType: crate::UnityEngine::UIElements::HelpBoxMessageType) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_Il2CppString_HelpBoxMessageType1(text: __il::Gc<__il::Il2CppString>, messageType: crate::UnityEngine::UIElements::HelpBoxMessageType);
            inst fn UpdateIcon(messageType: crate::UnityEngine::UIElements::HelpBoxMessageType);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_HelpBoxMessageType1(text: __il::Gc<__il::Il2CppString>, messageType: crate::UnityEngine::UIElements::HelpBoxMessageType) = ".ctor";
            inst fn get_messageType() -> crate::UnityEngine::UIElements::HelpBoxMessageType;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_messageType(value: crate::UnityEngine::UIElements::HelpBoxMessageType);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+HelpBox+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "HelpBox/UxmlFactory", feature = "UnityEngine+UIElements+HelpBox+UxmlFactory")]
    class HelpBox_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::HelpBox>, __il::Gc<crate::UnityEngine::UIElements::HelpBox_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+HelpBox+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "HelpBox/UxmlTraits", feature = "UnityEngine+UIElements+HelpBox+UxmlTraits")]
    class HelpBox_UxmlTraits: crate::UnityEngine::UIElements::VisualElement_UxmlTraits {
        fields {
            pub m_Text: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_MessageType: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::HelpBoxMessageType>>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
