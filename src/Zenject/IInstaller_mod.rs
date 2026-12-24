use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "IInstaller", feature = "Zenject+IInstaller")]
    interface IInstaller, contract = IInstaller_Methods {
        methods {
            virtual(0) fn InstallBindings();
            virtual(1) fn get_IsEnabled() -> bool;
        }
    }
}
