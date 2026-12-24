use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IUxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IUxmlFactory", feature = "UnityEngine+UIElements+IUxmlFactory")]
    interface IUxmlFactory, contract = IUxmlFactory_Methods {
        implements {
            crate::UnityEngine::UIElements::IBaseUxmlFactory,
        }
        methods {
            virtual(0) fn Create(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
        }
    }
}
