use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+GroupBox")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "GroupBox", feature = "UnityEngine+UIElements+GroupBox")]
    class GroupBox: crate::UnityEngine::UIElements::BindableElement {
        implements {
            crate::UnityEngine::UIElements::IGroupBox,
        }
        fields {
            pub m_TitleLabel: __il::Gc<crate::UnityEngine::UIElements::Label>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+GroupBox+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::GroupBox_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+GroupBox+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::GroupBox_UxmlTraits;
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(text: __il::Gc<__il::Il2CppString>);
            inst fn UnityEngine_UIElements_IGroupBox_OnOptionAdded(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>) = "UnityEngine.UIElements.IGroupBox.OnOptionAdded";
            inst fn UnityEngine_UIElements_IGroupBox_OnOptionRemoved(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>) = "UnityEngine.UIElements.IGroupBox.OnOptionRemoved";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(text: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+GroupBox+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "GroupBox/UxmlFactory", feature = "UnityEngine+UIElements+GroupBox+UxmlFactory")]
    class GroupBox_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::GroupBox>, __il::Gc<crate::UnityEngine::UIElements::GroupBox_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+GroupBox+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "GroupBox/UxmlTraits", feature = "UnityEngine+UIElements+GroupBox+UxmlTraits")]
    class GroupBox_UxmlTraits: crate::UnityEngine::UIElements::BindableElement_UxmlTraits {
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
