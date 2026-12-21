use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Caching")]
cordl_type! {
    #[il2cpp("UnityEngine", "Caching", feature = "UnityEngine+Caching")]
    class Caching: __il::Il2CppObject {
        methods {
            static fn AddCache_Il2CppString0(cachePath: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Cache = "AddCache";
            static fn AddCache_Injected(cachePath: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, isReadonly: bool, ret: __il::ByRefMut<crate::UnityEngine::Cache>);
            static fn AddCache__cordl_bool1(cachePath: __il::Gc<__il::Il2CppString>, isReadonly: bool) -> crate::UnityEngine::Cache = "AddCache";
            static fn ClearAllCachedVersions(assetBundleName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ClearCachedVersion(assetBundleName: __il::Gc<__il::Il2CppString>, hash: crate::UnityEngine::Hash128) -> bool;
            static fn ClearCachedVersionInternal(assetBundleName: __il::Gc<__il::Il2CppString>, hash: crate::UnityEngine::Hash128) -> bool;
            static fn ClearCachedVersionInternal_Injected(assetBundleName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, hash: __il::ByRef<crate::UnityEngine::Hash128>) -> bool;
            static fn ClearCachedVersions(assetBundleName: __il::Gc<__il::Il2CppString>, hash: crate::UnityEngine::Hash128, keepInputVersion: bool) -> bool;
            static fn ClearCachedVersions_Injected(assetBundleName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, hash: __il::ByRef<crate::UnityEngine::Hash128>, keepInputVersion: bool) -> bool;
            static fn ClearOtherCachedVersions(assetBundleName: __il::Gc<__il::Il2CppString>, hash: crate::UnityEngine::Hash128) -> bool;
            static fn GetCacheByPath(cachePath: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Cache;
            static fn GetCacheByPath_Injected(cachePath: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, ret: __il::ByRefMut<crate::UnityEngine::Cache>);
            static fn IsVersionCached_CachedAssetBundle0(cachedBundle: crate::UnityEngine::CachedAssetBundle) -> bool = "IsVersionCached";
            static fn IsVersionCached_Il2CppString_Il2CppString_Hash128_1(url: __il::Gc<__il::Il2CppString>, assetBundleName: __il::Gc<__il::Il2CppString>, hash: crate::UnityEngine::Hash128) -> bool = "IsVersionCached";
            static fn IsVersionCached_Injected(url: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, assetBundleName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, hash: __il::ByRef<crate::UnityEngine::Hash128>) -> bool;
            static fn get_currentCacheForWriting() -> crate::UnityEngine::Cache;
            static fn get_currentCacheForWriting_Injected(ret: __il::ByRefMut<crate::UnityEngine::Cache>);
            static fn get_defaultCache() -> crate::UnityEngine::Cache;
            static fn get_defaultCache_Injected(ret: __il::ByRefMut<crate::UnityEngine::Cache>);
            static fn get_ready() -> bool;
            static fn set_compressionEnabled(value: bool);
            static fn set_currentCacheForWriting(value: crate::UnityEngine::Cache);
            static fn set_currentCacheForWriting_Injected(value: __il::ByRef<crate::UnityEngine::Cache>);
        }
    }
}
