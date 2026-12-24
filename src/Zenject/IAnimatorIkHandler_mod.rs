use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IAnimatorIkHandler")]
cordl_type! {
    #[il2cpp("Zenject", "IAnimatorIkHandler", feature = "Zenject+IAnimatorIkHandler")]
    interface IAnimatorIkHandler, contract = IAnimatorIkHandler_Methods {
        methods {
            virtual(0) fn OnAnimatorIk();
        }
    }
}
