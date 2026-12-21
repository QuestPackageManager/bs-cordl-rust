use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+Initialization+CacheInitializationData")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.Initialization", "CacheInitializationData", feature = "UnityEngine+AddressableAssets+Initialization+CacheInitializationData")]
    class CacheInitializationData: __il::Il2CppObject {
        fields {
            pub m_CompressionEnabled: bool,
            pub m_CacheDirectoryOverride: __il::Gc<__il::Il2CppString>,
            pub m_LimitCacheSize: bool,
            pub m_MaximumCacheSize: i64,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_CacheDirectoryOverride() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CompressionEnabled() -> bool;
            inst fn get_LimitCacheSize() -> bool;
            inst fn get_MaximumCacheSize() -> i64;
            inst fn set_CacheDirectoryOverride(value: __il::Gc<__il::Il2CppString>);
            inst fn set_CompressionEnabled(value: bool);
            inst fn set_LimitCacheSize(value: bool);
            inst fn set_MaximumCacheSize(value: i64);
        }
    }
}
