use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Foldout")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Foldout", feature = "UnityEngine+UIElements+Foldout")]
    class Foldout: crate::UnityEngine::UIElements::BindableElement {
        implements {
            crate::UnityEngine::UIElements::INotifyValueChanged_1<bool>,
        }
        fields {
            pub m_Toggle: __il::Gc<crate::UnityEngine::UIElements::Toggle>,
            pub m_Container: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Value: bool,
            pub m_NavigationManipulator: __il::Gc<crate::UnityEngine::UIElements::KeyboardNavigationManipulator>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Foldout+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Foldout_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Foldout+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Foldout_UxmlTraits;
        }
        methods {
            inst fn Apply_EventBase0(op: crate::UnityEngine::UIElements::KeyboardNavigationOperation, sourceEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>) = "Apply";
            inst fn Apply_KeyboardNavigationOperation1(op: crate::UnityEngine::UIElements::KeyboardNavigationOperation) -> bool = "Apply";
            ctor fn New();
            inst fn OnAttachToPanel(evt: __il::Gc<crate::UnityEngine::UIElements::AttachToPanelEvent>);
            virtual(132) fn OnViewDataReady();
            inst fn SetValueWithoutNotify(newValue: bool);
            inst fn __ctor_b__39_0(evt: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<bool>>) = "<.ctor>b__39_0";
            inst fn _ctor() = ".ctor";
            virtual(135) fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(16) fn get_focusable() -> bool;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_toggle() -> __il::Gc<crate::UnityEngine::UIElements::Toggle>;
            inst fn get_toggleOnLabelClick() -> bool;
            inst fn get_value() -> bool;
            virtual(17) fn set_focusable(value: bool);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_toggleOnLabelClick(value: bool);
            inst fn set_value(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Foldout+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Foldout/UxmlFactory", feature = "UnityEngine+UIElements+Foldout+UxmlFactory")]
    class Foldout_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Foldout>, __il::Gc<crate::UnityEngine::UIElements::Foldout_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Foldout+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Foldout/UxmlTraits", feature = "UnityEngine+UIElements+Foldout+UxmlTraits")]
    class Foldout_UxmlTraits: crate::UnityEngine::UIElements::BindableElement_UxmlTraits {
        fields {
            pub m_Text: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_Value: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
