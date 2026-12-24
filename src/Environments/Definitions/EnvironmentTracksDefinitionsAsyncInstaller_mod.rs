use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Environments+Definitions+EnvironmentTracksDefinitionsAsyncInstaller")]
cordl_type! {
    #[il2cpp("Environments.Definitions", "EnvironmentTracksDefinitionsAsyncInstaller", feature = "Environments+Definitions+EnvironmentTracksDefinitionsAsyncInstaller")]
    class EnvironmentTracksDefinitionsAsyncInstaller: crate::BGLib::AppFlow::Initialization::AddressablesAsyncInstaller_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO>>, marker = UnityObject {
        fields {
            pub _environmentTracksDefinitions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO>>>,
        }
        methods {
            virtual(9) fn InstallBindings();
            virtual(13) fn LoadResourcesBeforeInstall(tracksDefinitions: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO>>>, registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_assetLabelRuntimeKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
