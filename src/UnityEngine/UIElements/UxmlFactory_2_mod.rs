use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlFactory_2")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlFactory`2", feature = "UnityEngine+UIElements+UxmlFactory_2")]
    class UxmlFactory_2<TCreatedType, TTraits>: crate::UnityEngine::UIElements::BaseUxmlFactory_2<TCreatedType, TTraits> {
        implements {
            crate::UnityEngine::UIElements::IBaseUxmlFactory,
            crate::UnityEngine::UIElements::IUxmlFactory,
        }
        methods {
            virtual(13) fn Create(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
