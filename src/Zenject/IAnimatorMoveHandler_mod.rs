use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IAnimatorMoveHandler")]
cordl_type! {
    #[il2cpp("Zenject", "IAnimatorMoveHandler", feature = "Zenject+IAnimatorMoveHandler")]
    interface IAnimatorMoveHandler {
        methods {
            virtual(0) fn OnAnimatorMove();
        }
    }
}
