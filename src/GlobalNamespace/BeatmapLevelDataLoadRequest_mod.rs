use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelDataLoadRequest")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelDataLoadRequest", feature = "BeatmapLevelDataLoadRequest")]
    class BeatmapLevelDataLoadRequest: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _task: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IBeatmapLevelData>>>,
            pub _assetBundlePath: __il::Gc<__il::Il2CppString>,
            pub _levelDataAssetName: __il::Gc<__il::Il2CppString>,
            pub _internalCancellationSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _externalCancellationTokens: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Threading::CancellationToken>>,
            pub assetBundle: __il::Gc<crate::UnityEngine::AssetBundle>,
        }
        methods {
            inst fn CreateInvalidBundleContentException() -> __il::Gc<crate::System::IO::InvalidDataException>;
            inst fn Dispose();
            static fn LoadAssetAsync<T>(bundle: __il::Gc<crate::UnityEngine::AssetBundle>, assetName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>>;
            inst fn LoadDataAsync(externalCancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IBeatmapLevelData>>>;
            inst fn LoadDataAsyncInternal(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IBeatmapLevelData>>>;
            ctor fn New(assetBundlePath: __il::Gc<__il::Il2CppString>, levelDataAssetName: __il::Gc<__il::Il2CppString>);
            inst fn ThrowIfExternalCancellationRequested();
            inst fn UnloadBundle();
            inst fn _ctor(assetBundlePath: __il::Gc<__il::Il2CppString>, levelDataAssetName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_HasFailed() -> bool;
            inst fn get_HasValidResult() -> bool;
        }
    }
}
