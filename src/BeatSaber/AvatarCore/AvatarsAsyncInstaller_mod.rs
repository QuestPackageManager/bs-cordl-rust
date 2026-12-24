use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarsAsyncInstaller")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarsAsyncInstaller", feature = "BeatSaber+AvatarCore+AvatarsAsyncInstaller")]
    class AvatarsAsyncInstaller: crate::BGLib::AppFlow::Initialization::AddressablesAsyncInstaller_1<__il::Gc<crate::BeatSaber::AvatarCore::AbstractAdapterInstallerSO>>, marker = UnityObject {
        methods {
            virtual(9) fn InstallBindings();
            virtual(13) fn LoadResourcesBeforeInstall(adaptersInstallers: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::BeatSaber::AvatarCore::AbstractAdapterInstallerSO>>>, registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_assetLabelRuntimeKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
