use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalLeaderboardsAsyncLoader")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardsAsyncLoader", feature = "LocalLeaderboardsAsyncLoader")]
    class LocalLeaderboardsAsyncLoader: crate::BGLib::AppFlow::Initialization::AsyncInstaller {
        methods {
            virtual(8) fn InstallBindings();
            virtual(9) fn LoadResourcesBeforeInstall(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>);
            virtual(10) fn LoadResourcesBeforeInstallAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
