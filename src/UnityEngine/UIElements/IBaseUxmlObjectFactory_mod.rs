use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IBaseUxmlObjectFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IBaseUxmlObjectFactory", feature = "UnityEngine+UIElements+IBaseUxmlObjectFactory")]
    interface IBaseUxmlObjectFactory, contract = IBaseUxmlObjectFactory_Methods {
        implements {
            crate::UnityEngine::UIElements::IBaseUxmlFactory,
        }
    }
}
