use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Environments+Definitions+EnvironmentsAsyncInstaller")]
cordl_type! {
    #[il2cpp("Environments.Definitions", "EnvironmentsAsyncInstaller", feature = "Environments+Definitions+EnvironmentsAsyncInstaller")]
    class EnvironmentsAsyncInstaller: crate::BGLib::AppFlow::Initialization::AddressablesAsyncInstaller_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>, marker = UnityObject {
        fields {
            pub _environmentInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>,
        }
        methods {
            virtual(9) fn InstallBindings();
            static fn LoadEnvironmentInfoListAsync() -> crate::System::Nullable_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>>>;
            virtual(13) fn LoadResourcesBeforeInstall(environmentInfos: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>, registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_assetLabelRuntimeKey() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_telemetryEventName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
