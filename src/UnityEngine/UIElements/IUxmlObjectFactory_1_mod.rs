use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IUxmlObjectFactory_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IUxmlObjectFactory`1", feature = "UnityEngine+UIElements+IUxmlObjectFactory_1")]
    interface IUxmlObjectFactory_1<T> {
        implements {
            crate::UnityEngine::UIElements::IBaseUxmlFactory,
            crate::UnityEngine::UIElements::IBaseUxmlObjectFactory,
        }
        methods {
            virtual(0) fn CreateObject(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> T;
        }
    }
}
