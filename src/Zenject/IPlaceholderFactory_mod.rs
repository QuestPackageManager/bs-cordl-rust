use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IPlaceholderFactory")]
cordl_type! {
    #[il2cpp("Zenject", "IPlaceholderFactory", feature = "Zenject+IPlaceholderFactory")]
    interface IPlaceholderFactory, contract = IPlaceholderFactory_Methods {
        implements {
            crate::Zenject::IValidatable,
        }
    }
}
