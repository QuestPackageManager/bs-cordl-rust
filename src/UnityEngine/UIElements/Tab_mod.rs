use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Tab")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Tab", feature = "UnityEngine+UIElements+Tab")]
    class Tab: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub selected: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Tab>>>,
            pub closing: __il::Gc<crate::System::Func_1<bool>>,
            pub closed: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Tab>>>,
            pub m_Label: __il::Gc<__il::Il2CppString>,
            pub m_IconImage: crate::UnityEngine::UIElements::Background,
            pub m_Closeable: bool,
            pub m_ContentContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_DragHandle: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_CloseButton: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_TabHeader: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_TabHeaderImage: __il::Gc<crate::UnityEngine::UIElements::Image>,
            pub m_TabHeaderLabel: __il::Gc<crate::UnityEngine::UIElements::Label>,
            pub _dragger_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::TabDragger>,
            pub _index_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Tab+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Tab_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Tab+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Tab_UxmlTraits;
        }
        methods {
            inst fn AddCloseButton();
            inst fn AddDragHandles();
            inst fn EnableTabCloseButton(enable: bool);
            inst fn EnableTabDragHandles(enable: bool);
            ctor fn New_0();
            ctor fn New_Il2CppString_Background1(label: __il::Gc<__il::Il2CppString>, iconImage: crate::UnityEngine::UIElements::Background);
            inst fn OnCloseButtonClicked(evt: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnTabClicked(_cordl__: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn RemoveCloseButton();
            inst fn RemoveDragHandles();
            inst fn SetActive();
            inst fn SetInactive();
            inst fn UpdateTooltip(evt: __il::Gc<crate::UnityEngine::UIElements::TooltipEvent>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Background1(label: __il::Gc<__il::Il2CppString>, iconImage: crate::UnityEngine::UIElements::Background) = ".ctor";
            inst fn add_closed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Tab>>>);
            inst fn add_selected(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Tab>>>);
            inst fn get_closeable() -> bool;
            virtual(138) fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_iconImage() -> crate::UnityEngine::UIElements::Background;
            inst fn get_index() -> i32;
            inst fn get_label() -> __il::Gc<__il::Il2CppString>;
            inst fn get_tabHeader() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn remove_closed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Tab>>>);
            inst fn remove_selected(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Tab>>>);
            inst fn set_closeable(value: bool);
            inst fn set_iconImage(value: crate::UnityEngine::UIElements::Background);
            inst fn set_index(value: i32);
            inst fn set_label(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Tab+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Tab/UxmlFactory", feature = "UnityEngine+UIElements+Tab+UxmlFactory")]
    class Tab_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Tab>, __il::Gc<crate::UnityEngine::UIElements::Tab_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Tab+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Tab/UxmlTraits", feature = "UnityEngine+UIElements+Tab+UxmlTraits")]
    class Tab_UxmlTraits: crate::UnityEngine::UIElements::VisualElement_UxmlTraits {
        fields {
            pub m_Label: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_IconImage: __il::Gc<crate::UnityEngine::UIElements::UxmlImageAttributeDescription>,
            pub m_Closeable: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
