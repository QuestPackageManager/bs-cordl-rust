use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Button")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Button", feature = "UnityEngine+UIElements+Button")]
    class Button: crate::UnityEngine::UIElements::TextElement {
        fields {
            pub m_Clickable: __il::Gc<crate::UnityEngine::UIElements::Clickable>,
            pub m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub m_ImageElement: __il::Gc<crate::UnityEngine::UIElements::Image>,
            pub m_IconImage: crate::UnityEngine::UIElements::Background,
            pub m_Text: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Button+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Button_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Button+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Button_UxmlTraits;
        }
        methods {
            virtual(134) fn DoMeasure(desiredWidth: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, desiredHeight: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode) -> crate::UnityEngine::Vector2;
            ctor fn New_0();
            ctor fn New_Action2(clickEvent: __il::Gc<crate::System::Action>);
            ctor fn New_Background_Action1(iconImage: crate::UnityEngine::UIElements::Background, clickEvent: __il::Gc<crate::System::Action>);
            inst fn OnNavigationSubmit(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationSubmitEvent>);
            inst fn ResetButtonHierarchy();
            inst fn UpdateButtonHierarchy();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Action2(clickEvent: __il::Gc<crate::System::Action>) = ".ctor";
            inst fn _ctor_Background_Action1(iconImage: crate::UnityEngine::UIElements::Background, clickEvent: __il::Gc<crate::System::Action>) = ".ctor";
            inst fn get_clickable() -> __il::Gc<crate::UnityEngine::UIElements::Clickable>;
            inst fn get_iconImage() -> crate::UnityEngine::UIElements::Background;
            virtual(203) fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_clickable(value: __il::Gc<crate::UnityEngine::UIElements::Clickable>);
            inst fn set_iconImage(value: crate::UnityEngine::UIElements::Background);
            virtual(204) fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Button+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Button/UxmlFactory", feature = "UnityEngine+UIElements+Button+UxmlFactory")]
    class Button_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Button>, __il::Gc<crate::UnityEngine::UIElements::Button_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Button+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Button/UxmlTraits", feature = "UnityEngine+UIElements+Button+UxmlTraits")]
    class Button_UxmlTraits: crate::UnityEngine::UIElements::TextElement_UxmlTraits {
        fields {
            pub m_IconImage: __il::Gc<crate::UnityEngine::UIElements::UxmlImageAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
