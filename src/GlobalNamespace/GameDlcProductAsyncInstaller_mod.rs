use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameDlcProductAsyncInstaller")]
cordl_type! {
    #[il2cpp("", "GameDlcProductAsyncInstaller", feature = "GameDlcProductAsyncInstaller")]
    class GameDlcProductAsyncInstaller: crate::BGLib::AppFlow::Initialization::AddressablesAsyncInstaller_1<__il::Gc<crate::GlobalNamespace::GameDlcProductSO>>, marker = UnityObject {
        fields {
            pub _gameDlcProducts: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::GameDlcProductSO>>>,
        }
        methods {
            virtual(9) fn InstallBindings();
            virtual(13) fn LoadResourcesBeforeInstall(assets: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::GameDlcProductSO>>>, registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_assetLabelRuntimeKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
