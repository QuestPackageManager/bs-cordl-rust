use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalLeaderboardsAsyncLoader")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardsAsyncLoader", feature = "LocalLeaderboardsAsyncLoader")]
    class LocalLeaderboardsAsyncLoader: crate::BGLib::AppFlow::Initialization::AsyncInstaller, marker = UnityObject {
        methods {
            virtual(9) fn InstallBindings();
            virtual(10) fn LoadResourcesBeforeInstallAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
