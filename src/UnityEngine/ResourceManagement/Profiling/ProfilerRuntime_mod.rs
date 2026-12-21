use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Profiling+ProfilerRuntime")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Profiling", "ProfilerRuntime", feature = "UnityEngine+ResourceManagement+Profiling+ProfilerRuntime")]
    class ProfilerRuntime: __il::Il2CppObject {
        consts {
            kAssetDataTag: i32 = 2i32;
            kBundleDataTag: i32 = 1i32;
            kCatalogTag: i32 = 0i32;
            kSceneDataTag: i32 = 3i32;
        }
        methods {
            static fn AddAssetOperation(handle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle, status: crate::UnityEngine::ResourceManagement::Profiling::ContentStatus);
            static fn AddBundleOperation(handle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle, requestOptions: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::AssetBundleRequestOptions>, status: crate::UnityEngine::ResourceManagement::Profiling::ContentStatus, source: crate::UnityEngine::ResourceManagement::Util::BundleSource);
            static fn AddCatalog(buildHash: crate::UnityEngine::Hash128);
            static fn AddSceneOperation(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, status: crate::UnityEngine::ResourceManagement::Profiling::ContentStatus);
            static fn BundleReleased(bundleName: __il::Gc<__il::Il2CppString>);
            static fn GetContainingBundleNameForLocation(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> __il::Gc<__il::Il2CppString>;
            static fn GetSceneLoadCounterValue() -> i32;
            static fn Initialise();
            static fn InstanceOnOnLateUpdateDelegate(deltaTime: f32);
            static fn PushToProfilerStream();
            static fn RefreshChangedReferenceCounts();
            static fn SceneReleased(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>);
            static fn ShouldUpdateFrameDataWithOperationData(activeOperation: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>, frameReferenceCount: i32, framePercentComplete: f32, newDataOut: __il::ByRefMut<crate::System::ValueTuple_2<i32, f32>>) -> bool;
        }
    }
}
