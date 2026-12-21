use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindableElement")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindableElement", feature = "UnityEngine+UIElements+BindableElement")]
    class BindableElement: crate::UnityEngine::UIElements::VisualElement {
        implements {
            crate::UnityEngine::UIElements::IBindable,
        }
        fields {
            pub _binding_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::IBinding>,
            pub _bindingPath_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        consts {
            k_BindingPathTooltip: &'static str = "Default method to define a path to a serialized property. Most often used for Editor extensions and inspectors.";
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BindableElement+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::BindableElement_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+BindableElement+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::BindableElement_UxmlTraits;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_binding() -> __il::Gc<crate::UnityEngine::UIElements::IBinding>;
            inst fn set_bindingPath(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindableElement+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindableElement/UxmlFactory", feature = "UnityEngine+UIElements+BindableElement+UxmlFactory")]
    class BindableElement_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::BindableElement>, __il::Gc<crate::UnityEngine::UIElements::BindableElement_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindableElement+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindableElement/UxmlTraits", feature = "UnityEngine+UIElements+BindableElement+UxmlTraits")]
    class BindableElement_UxmlTraits: crate::UnityEngine::UIElements::VisualElement_UxmlTraits {
        fields {
            pub m_PropertyPath: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
