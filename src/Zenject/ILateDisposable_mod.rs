use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ILateDisposable")]
cordl_type! {
    #[il2cpp("Zenject", "ILateDisposable", feature = "Zenject+ILateDisposable")]
    interface ILateDisposable {
        methods {
            virtual(0) fn LateDispose();
        }
    }
}
