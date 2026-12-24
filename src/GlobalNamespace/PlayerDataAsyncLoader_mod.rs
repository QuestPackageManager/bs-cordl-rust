use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerDataAsyncLoader")]
cordl_type! {
    #[il2cpp("", "PlayerDataAsyncLoader", feature = "PlayerDataAsyncLoader")]
    class PlayerDataAsyncLoader: crate::BGLib::AppFlow::Initialization::AsyncInstaller, marker = UnityObject {
        fields {
            pub _playerDataContent: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(9) fn InstallBindings();
            virtual(10) fn LoadResourcesBeforeInstallAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
