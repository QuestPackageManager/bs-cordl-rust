use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+ResourceLocators+ContentCatalogData")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.ResourceLocators", "ContentCatalogData", feature = "UnityEngine+AddressableAssets+ResourceLocators+ContentCatalogData")]
    class ContentCatalogData: __il::Il2CppObject {
        fields {
            pub LocalHash: __il::Gc<__il::Il2CppString>,
            pub location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>,
            pub m_LocatorId: __il::Gc<__il::Il2CppString>,
            pub m_BuildResultHash: __il::Gc<__il::Il2CppString>,
            pub m_InstanceProviderData: crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData,
            pub m_SceneProviderData: crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData,
            pub m_ResourceProviderData: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData>>,
            pub m_Entries: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogDataEntry>>>,
            pub m_ProviderIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_InternalIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_KeyDataString: __il::Gc<__il::Il2CppString>,
            pub m_BucketDataString: __il::Gc<__il::Il2CppString>,
            pub m_EntryDataString: __il::Gc<__il::Il2CppString>,
            pub m_ExtraDataString: __il::Gc<__il::Il2CppString>,
            pub m_resourceTypes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ResourceManagement::Util::SerializedType>>,
            pub m_InternalIdPrefixes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            kBytesPerInt32: i32 = 4i32;
            kVersion: i32 = 2i32;
            k_EntryDataItemPerEntry: i32 = 7i32;
        }
        types {
            #[cfg(feature = "UnityEngine+AddressableAssets+ResourceLocators+ContentCatalogData+Bucket")]
            pub Bucket = crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData_Bucket;
            #[cfg(feature = "UnityEngine+AddressableAssets+ResourceLocators+ContentCatalogData+CompactLocation")]
            pub CompactLocation = crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData_CompactLocation;
        }
        methods {
            inst fn CleanData();
            inst fn CreateCustomLocator(overrideId: __il::Gc<__il::Il2CppString>, providerSuffix: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ResourceLocationMap>;
            inst fn CreateLocator(providerSuffix: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ResourceLocationMap>;
            static fn ExpandInternalId(internalIdPrefixes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, v: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetData() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogDataEntry>>>;
            static fn LoadFromFile(path: __il::Gc<__il::Il2CppString>, cacheSize: i32) -> __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ContentCatalogData>;
            ctor fn New_1();
            ctor fn New_Il2CppString0(id: __il::Gc<__il::Il2CppString>);
            inst fn SaveToFile(path: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString0(id: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_BuildResultHash() -> __il::Gc<__il::Il2CppString>;
            inst fn get_InstanceProviderData() -> crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData;
            inst fn get_InternalIds() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_ProviderId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ProviderIds() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_ResourceProviderData() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData>>;
            inst fn get_SceneProviderData() -> crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData;
            inst fn set_BuildResultHash(value: __il::Gc<__il::Il2CppString>);
            inst fn set_InstanceProviderData(value: crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData);
            inst fn set_ProviderId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ResourceProviderData(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData>>);
            inst fn set_SceneProviderData(value: crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+ResourceLocators+ContentCatalogData+Bucket"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.ResourceLocators", "ContentCatalogData/Bucket", feature = "UnityEngine+AddressableAssets+ResourceLocators+ContentCatalogData+Bucket")]
    struct ContentCatalogData_Bucket {
        fields {
            pub dataOffset: i32,
            pub entries: __il::Gc<__il::Il2CppArray<i32>>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+ResourceLocators+ContentCatalogData+CompactLocation"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.ResourceLocators", "ContentCatalogData/CompactLocation", feature = "UnityEngine+AddressableAssets+ResourceLocators+ContentCatalogData+CompactLocation")]
    class ContentCatalogData_CompactLocation: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation,
        }
        fields {
            pub m_Locator: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ResourceLocationMap>,
            pub m_InternalId: __il::Gc<__il::Il2CppString>,
            pub m_ProviderId: __il::Gc<__il::Il2CppString>,
            pub m_Dependency: __il::Gc<__il::Il2CppObject>,
            pub m_Data: __il::Gc<__il::Il2CppObject>,
            pub m_HashCode: i32,
            pub m_DependencyHashCode: i32,
            pub m_PrimaryKey: __il::Gc<__il::Il2CppString>,
            pub m_Type: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn Hash(t: __il::Gc<crate::System::Type>) -> i32;
            ctor fn New(locator: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ResourceLocationMap>, internalId: __il::Gc<__il::Il2CppString>, providerId: __il::Gc<__il::Il2CppString>, dependencyKey: __il::Gc<__il::Il2CppObject>, data: __il::Gc<__il::Il2CppObject>, depHash: i32, primaryKey: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(locator: __il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ResourceLocationMap>, internalId: __il::Gc<__il::Il2CppString>, providerId: __il::Gc<__il::Il2CppString>, dependencyKey: __il::Gc<__il::Il2CppObject>, data: __il::Gc<__il::Il2CppObject>, depHash: i32, primaryKey: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Data() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Dependencies() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>;
            inst fn get_DependencyHashCode() -> i32;
            inst fn get_HasDependencies() -> bool;
            inst fn get_InternalId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PrimaryKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ProviderId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ResourceType() -> __il::Gc<crate::System::Type>;
            inst fn set_PrimaryKey(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
