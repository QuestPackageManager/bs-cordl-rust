use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicAsyncInstaller")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicAsyncInstaller", feature = "BeatmapCharacteristicAsyncInstaller")]
    class BeatmapCharacteristicAsyncInstaller: crate::BGLib::AppFlow::Initialization::ScriptableObjectReferenceAsyncInstaller_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollectionSO>>, marker = UnityObject {
        methods {
            virtual(9) fn InstallBindings();
            static fn LoadCharacteristicCollectionAsync() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollectionSO>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_assetRuntimeKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
