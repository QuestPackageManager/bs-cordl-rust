use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TemplateContainer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TemplateContainer", feature = "UnityEngine+UIElements+TemplateContainer")]
    class TemplateContainer: crate::UnityEngine::UIElements::BindableElement {
        fields {
            pub _templateId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub m_ContentContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_TemplateSource: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
        }
        consts {
            k_ElementName: &'static str = "Instance";
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TemplateContainer+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::TemplateContainer_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+TemplateContainer+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::TemplateContainer_UxmlTraits;
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(templateId: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_VisualTreeAsset2(templateId: __il::Gc<__il::Il2CppString>, templateSource: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            inst fn SetContentContainer(content: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(templateId: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_VisualTreeAsset2(templateId: __il::Gc<__il::Il2CppString>, templateSource: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>) = ".ctor";
            virtual(138) fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_templateId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_templateSource() -> __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>;
            inst fn set_templateId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_templateSource(value: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TemplateContainer+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TemplateContainer/UxmlFactory", feature = "UnityEngine+UIElements+TemplateContainer+UxmlFactory")]
    class TemplateContainer_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::TemplateContainer>, __il::Gc<crate::UnityEngine::UIElements::TemplateContainer_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_uxmlName() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_uxmlQualifiedName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TemplateContainer+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TemplateContainer/UxmlTraits", feature = "UnityEngine+UIElements+TemplateContainer+UxmlTraits")]
    class TemplateContainer_UxmlTraits: crate::UnityEngine::UIElements::BindableElement_UxmlTraits {
        fields {
            pub m_Template: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
