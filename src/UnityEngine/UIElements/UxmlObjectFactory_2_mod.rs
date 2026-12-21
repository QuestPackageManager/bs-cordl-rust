use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlObjectFactory_2")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlObjectFactory`2", feature = "UnityEngine+UIElements+UxmlObjectFactory_2")]
    class UxmlObjectFactory_2<TCreatedType, TTraits>: crate::UnityEngine::UIElements::BaseUxmlFactory_2<TCreatedType, TTraits> {
        implements {
            crate::UnityEngine::UIElements::IBaseUxmlFactory,
            crate::UnityEngine::UIElements::IBaseUxmlObjectFactory,
            crate::UnityEngine::UIElements::IUxmlObjectFactory_1<TCreatedType>,
        }
        methods {
            virtual(13) fn CreateObject(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> TCreatedType;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
