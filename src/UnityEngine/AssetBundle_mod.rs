use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AssetBundle")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssetBundle", feature = "UnityEngine+AssetBundle")]
    class AssetBundle: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            inst fn GetAllAssetNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetAllAssetNames_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetAllLoadedAssetBundles() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::AssetBundle>>>;
            static fn GetAllLoadedAssetBundles_Native() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AssetBundle>>>;
            inst fn GetAllScenePaths() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetAllScenePaths_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn LoadAllAssetsAsync_0() -> __il::Gc<crate::UnityEngine::AssetBundleRequest> = "LoadAllAssetsAsync";
            inst fn LoadAllAssetsAsync_1<T>() -> __il::Gc<crate::UnityEngine::AssetBundleRequest> = "LoadAllAssetsAsync";
            inst fn LoadAllAssetsAsync_Type2(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::AssetBundleRequest> = "LoadAllAssetsAsync";
            inst fn LoadAssetAsync_Il2CppString0<T>(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AssetBundleRequest> = "LoadAssetAsync";
            inst fn LoadAssetAsync_Internal(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::AssetBundleRequest>;
            static fn LoadAssetAsync_Internal_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, _cordl_type: __il::Gc<crate::System::Type>) -> crate::System::IntPtr;
            inst fn LoadAssetAsync_Type1(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::AssetBundleRequest> = "LoadAssetAsync";
            inst fn LoadAssetWithSubAssetsAsync(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::AssetBundleRequest>;
            inst fn LoadAssetWithSubAssetsAsync_Internal(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::AssetBundleRequest>;
            static fn LoadAssetWithSubAssetsAsync_Internal_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, _cordl_type: __il::Gc<crate::System::Type>) -> crate::System::IntPtr;
            inst fn LoadAsset_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Object> = "LoadAsset";
            inst fn LoadAsset_Il2CppString1<T>(name: __il::Gc<__il::Il2CppString>) -> T = "LoadAsset";
            inst fn LoadAsset_Internal(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Object>;
            static fn LoadAsset_Internal_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, _cordl_type: __il::Gc<crate::System::Type>) -> crate::System::IntPtr;
            inst fn LoadAsset_Type2(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Object> = "LoadAsset";
            static fn LoadFromFile(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AssetBundle>;
            static fn LoadFromFileAsync_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AssetBundleCreateRequest> = "LoadFromFileAsync";
            static fn LoadFromFileAsync_Internal(path: __il::Gc<__il::Il2CppString>, crc: u32, offset: u64) -> __il::Gc<crate::UnityEngine::AssetBundleCreateRequest>;
            static fn LoadFromFileAsync_Internal_Injected(path: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, crc: u32, offset: u64) -> crate::System::IntPtr;
            static fn LoadFromFileAsync_u32_1(path: __il::Gc<__il::Il2CppString>, crc: u32) -> __il::Gc<crate::UnityEngine::AssetBundleCreateRequest> = "LoadFromFileAsync";
            static fn LoadFromFile_Internal(path: __il::Gc<__il::Il2CppString>, crc: u32, offset: u64) -> __il::Gc<crate::UnityEngine::AssetBundle>;
            static fn LoadFromFile_Internal_Injected(path: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, crc: u32, offset: u64) -> crate::System::IntPtr;
            ctor fn New();
            inst fn Unload(unloadAllLoadedObjects: bool);
            inst fn UnloadAsync(unloadAllLoadedObjects: bool) -> __il::Gc<crate::UnityEngine::AssetBundleUnloadOperation>;
            static fn UnloadAsync_Injected(_unity_self: crate::System::IntPtr, unloadAllLoadedObjects: bool) -> crate::System::IntPtr;
            static fn Unload_Injected(_unity_self: crate::System::IntPtr, unloadAllLoadedObjects: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
