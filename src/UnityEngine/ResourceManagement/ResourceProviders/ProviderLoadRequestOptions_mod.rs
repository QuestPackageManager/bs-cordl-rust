use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+ProviderLoadRequestOptions"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "ProviderLoadRequestOptions", feature = "UnityEngine+ResourceManagement+ResourceProviders+ProviderLoadRequestOptions")]
    class ProviderLoadRequestOptions: __il::Il2CppObject {
        fields {
            pub m_IgnoreFailures: bool,
            pub m_WebRequestTimeout: i32,
            pub m_LocalCachePath: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceProviders+ProviderLoadRequestOptions+SerializationAdatapter")]
            pub SerializationAdatapter = crate::UnityEngine::ResourceManagement::ResourceProviders::ProviderLoadRequestOptions_SerializationAdatapter;
        }
        methods {
            inst fn Copy() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ProviderLoadRequestOptions>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_IgnoreFailures() -> bool;
            inst fn get_LocalCachePath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_WebRequestTimeout() -> i32;
            inst fn set_IgnoreFailures(value: bool);
            inst fn set_LocalCachePath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_WebRequestTimeout(value: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+ProviderLoadRequestOptions+SerializationAdatapter"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "ProviderLoadRequestOptions/SerializationAdatapter", feature = "UnityEngine+ResourceManagement+ResourceProviders+ProviderLoadRequestOptions+SerializationAdatapter")]
    class ProviderLoadRequestOptions_SerializationAdatapter: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter,
            crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ProviderLoadRequestOptions>>,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceProviders+ProviderLoadRequestOptions+SerializationAdatapter+Data")]
            pub Data = crate::UnityEngine::ResourceManagement::ResourceProviders::ProviderLoadRequestOptions_SerializationAdatapter_Data;
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_ResourceManagement_Util_BinaryStorageBuffer_ISerializationAdapter_Deserialize(reader: __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Reader>, t: __il::Gc<crate::System::Type>, offset: u32, _cordl_size: __il::ByRefMut<u32>) -> __il::Gc<__il::Il2CppObject> = "UnityEngine.ResourceManagement.Util.BinaryStorageBuffer.ISerializationAdapter.Deserialize";
            inst fn UnityEngine_ResourceManagement_Util_BinaryStorageBuffer_ISerializationAdapter_Serialize(writer: __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Writer>, val: __il::Gc<__il::Il2CppObject>) -> u32 = "UnityEngine.ResourceManagement.Util.BinaryStorageBuffer.ISerializationAdapter.Serialize";
            inst fn UnityEngine_ResourceManagement_Util_BinaryStorageBuffer_ISerializationAdapter_get_Dependencies() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>> = "UnityEngine.ResourceManagement.Util.BinaryStorageBuffer.ISerializationAdapter.get_Dependencies";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+ProviderLoadRequestOptions+SerializationAdatapter+Data"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "ProviderLoadRequestOptions/SerializationAdatapter/Data", feature = "UnityEngine+ResourceManagement+ResourceProviders+ProviderLoadRequestOptions+SerializationAdatapter+Data")]
    struct ProviderLoadRequestOptions_SerializationAdatapter_Data {
        fields {
            pub ignoreFailures: bool,
            pub requestTimeout: i32,
            pub localCachePathOffset: u32,
        }
    }
}
