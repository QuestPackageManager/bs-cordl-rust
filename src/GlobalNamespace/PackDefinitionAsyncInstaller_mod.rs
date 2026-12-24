use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PackDefinitionAsyncInstaller")]
cordl_type! {
    #[il2cpp("", "PackDefinitionAsyncInstaller", feature = "PackDefinitionAsyncInstaller")]
    class PackDefinitionAsyncInstaller: crate::BGLib::AppFlow::Initialization::AddressablesAsyncInstaller_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>, marker = UnityObject {
        fields {
            pub _packDefinitions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>,
        }
        methods {
            virtual(9) fn InstallBindings();
            static fn LoadPackDefinitionListAsync() -> crate::System::Nullable_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>>>;
            virtual(13) fn LoadResourcesBeforeInstall(assets: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>, registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_assetLabelRuntimeKey() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_telemetryEventName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
