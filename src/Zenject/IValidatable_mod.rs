use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IValidatable")]
cordl_type! {
    #[il2cpp("Zenject", "IValidatable", feature = "Zenject+IValidatable")]
    interface IValidatable, contract = IValidatable_Methods {
        methods {
            virtual(0) fn Validate();
        }
    }
}
