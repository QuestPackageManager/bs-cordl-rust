use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AsyncInstaller")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AsyncInstaller", feature = "BGLib+AppFlow+Initialization+AsyncInstaller")]
    class AsyncInstaller: crate::Zenject::MonoInstaller {
        types {
            #[cfg(feature = "BGLib+AppFlow+Initialization+AsyncInstaller+IInstallerRegistry")]
            IInstallerRegistry = crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry;
        }
        methods {
            virtual(9) fn LoadResourcesBeforeInstall(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>);
            virtual(10) fn LoadResourcesBeforeInstallAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AsyncInstaller+IInstallerRegistry")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AsyncInstaller/IInstallerRegistry", feature = "BGLib+AppFlow+Initialization+AsyncInstaller+IInstallerRegistry")]
    interface AsyncInstaller_IInstallerRegistry {
        methods {
            virtual(0) fn AddMonoInstaller(newMonoInstaller: __il::Gc<crate::Zenject::MonoInstaller>);
            virtual(1) fn AddScriptableObjectInstaller(newScriptableObjectInstaller: __il::Gc<crate::Zenject::ScriptableObjectInstaller>);
        }
    }
}
