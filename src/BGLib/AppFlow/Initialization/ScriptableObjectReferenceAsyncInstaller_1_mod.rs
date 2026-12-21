use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BGLib+AppFlow+Initialization+ScriptableObjectReferenceAsyncInstaller_1"
)]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "ScriptableObjectReferenceAsyncInstaller`1", feature = "BGLib+AppFlow+Initialization+ScriptableObjectReferenceAsyncInstaller_1")]
    class ScriptableObjectReferenceAsyncInstaller_1<T>: crate::BGLib::AppFlow::Initialization::AsyncInstaller {
        fields {
            pub _operationHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<T>,
        }
        methods {
            virtual(8) fn InstallBindings();
            static fn LoadAsync(runtimeKey: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<T>;
            inst fn LoadResourcesBeforeInstall(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, _cordl__: __il::Gc<crate::Zenject::DiContainer>);
            inst fn LoadResourcesBeforeInstallAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, _cordl__: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_assetRuntimeKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
