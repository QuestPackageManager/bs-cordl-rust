use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AddressablesAsyncInstaller_1")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AddressablesAsyncInstaller`1", feature = "BGLib+AppFlow+Initialization+AddressablesAsyncInstaller_1")]
    class AddressablesAsyncInstaller_1<T>: crate::BGLib::AppFlow::Initialization::AsyncInstaller, contract = AddressablesAsyncInstaller_1_Methods, marker = UnityObject {
        fields {
            pub _handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<T>>>,
        }
        methods {
            abstract(13) fn LoadResourcesBeforeInstall(assets: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>);
            inst fn LoadResourcesBeforeInstallAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
            abstract(12) fn get_assetLabelRuntimeKey() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_telemetryEventName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
