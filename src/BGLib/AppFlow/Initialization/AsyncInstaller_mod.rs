use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AsyncInstaller")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AsyncInstaller", feature = "BGLib+AppFlow+Initialization+AsyncInstaller")]
    class AsyncInstaller: crate::BGLib::AppFlow::Initialization::AsyncLoader, contract = AsyncInstaller_Methods, marker = UnityObject {
        implements {
            crate::Zenject::IInstaller,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            abstract(9) fn InstallBindings();
            virtual(5) fn LoadInternalAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            abstract(10) fn LoadResourcesBeforeInstallAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            virtual(8) fn get_IsEnabled() -> bool;
            virtual(4) fn get_synchronizationStep() -> crate::BGLib::AppFlow::Initialization::AsyncLoader_SynchronizationStep;
        }
    }
}
