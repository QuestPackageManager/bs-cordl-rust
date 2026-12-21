use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AddressablesAsyncInstaller_1")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AddressablesAsyncInstaller`1", feature = "BGLib+AppFlow+Initialization+AddressablesAsyncInstaller_1")]
    class AddressablesAsyncInstaller_1<T>: crate::BGLib::AppFlow::Initialization::AsyncInstaller {
        fields {
            pub _handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<T>>>,
        }
        methods {
            static fn GetLocations(runtimeKey: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>;
            static fn LoadAsync(runtimeKey: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<T>>>>;
            inst fn LoadResourcesBeforeInstallAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn LoadResourcesBeforeInstall_AsyncInstaller_IInstallerRegistry_DiContainer0(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, _cordl__: __il::Gc<crate::Zenject::DiContainer>) = "LoadResourcesBeforeInstall";
            virtual(13) fn LoadResourcesBeforeInstall_IList_1_AsyncInstaller_IInstallerRegistry1(assets: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>) = "LoadResourcesBeforeInstall";
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_assetLabelRuntimeKey() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_telemetryEventName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
