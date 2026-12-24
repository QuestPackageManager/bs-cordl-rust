use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+IInstallerRegistry")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "IInstallerRegistry", feature = "BGLib+AppFlow+Initialization+IInstallerRegistry")]
    interface IInstallerRegistry, contract = IInstallerRegistry_Methods {
        methods {
            virtual(0) fn AddInstaller(newInstaller: __il::Gc<crate::Zenject::IInstaller>);
        }
    }
}
