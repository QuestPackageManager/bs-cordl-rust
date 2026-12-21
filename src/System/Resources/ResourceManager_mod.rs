use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+ResourceManager")]
cordl_type! {
    #[il2cpp("System.Resources", "ResourceManager", feature = "System+Resources+ResourceManager")]
    class ResourceManager: __il::Il2CppObject {
        fields {
            pub BaseNameField: __il::Gc<__il::Il2CppString>,
            pub ResourceSets: __il::Gc<crate::System::Collections::Hashtable>,
            pub _resourceSets: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Resources::ResourceSet>>>,
            pub moduleDir: __il::Gc<__il::Il2CppString>,
            pub MainAssembly: __il::Gc<crate::System::Reflection::Assembly>,
            pub _locationInfo: __il::Gc<crate::System::Type>,
            pub _userResourceSet: __il::Gc<crate::System::Type>,
            pub _neutralResourcesCulture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub _lastUsedResourceCache: __il::Gc<crate::System::Resources::ResourceManager_CultureNameResourceSetPair>,
            pub _ignoreCase: bool,
            pub UseManifest: bool,
            pub UseSatelliteAssem: bool,
            pub _fallbackLoc: crate::System::Resources::UltimateResourceFallbackLocation,
            pub _satelliteContractVersion: __il::Gc<crate::System::Version>,
            pub _lookedForSatelliteContractVersion: bool,
            pub _callingAssembly: __il::Gc<crate::System::Reflection::Assembly>,
            pub m_callingAssembly: __il::Gc<crate::System::Reflection::RuntimeAssembly>,
            pub resourceGroveler: __il::Gc<crate::System::Resources::IResourceGroveler>,
        }
        types {
            #[cfg(feature = "System+Resources+ResourceManager+CultureNameResourceSetPair")]
            pub CultureNameResourceSetPair = crate::System::Resources::ResourceManager_CultureNameResourceSetPair;
            #[cfg(feature = "System+Resources+ResourceManager+ResourceManagerMediator")]
            pub ResourceManagerMediator = crate::System::Resources::ResourceManager_ResourceManagerMediator;
        }
        methods {
            static fn AddResourceSet(localResourceSets: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Resources::ResourceSet>>>, cultureName: __il::Gc<__il::Il2CppString>, rs: __il::ByRefMut<__il::Gc<crate::System::Resources::ResourceSet>>);
            inst fn CommonAssemblyInit();
            static fn CompareNames(asmTypeName1: __il::Gc<__il::Il2CppString>, typeName2: __il::Gc<__il::Il2CppString>, asmName2: __il::Gc<crate::System::Reflection::AssemblyName>) -> bool;
            inst fn GetFirstResourceSet(culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<crate::System::Resources::ResourceSet>;
            virtual(5) fn GetResourceFileName(culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppString>;
            static fn GetSatelliteContractVersion(a: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<crate::System::Version>;
            virtual(7) fn GetString(name: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppString>;
            inst fn Init();
            inst fn InternalGetResourceSet_ByRefMut1(requestedCulture: __il::Gc<crate::System::Globalization::CultureInfo>, createIfNotExists: bool, tryParents: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Resources::ResourceSet> = "InternalGetResourceSet";
            virtual(6) fn InternalGetResourceSet_CultureInfo__cordl_bool__cordl_bool0(culture: __il::Gc<crate::System::Globalization::CultureInfo>, createIfNotExists: bool, tryParents: bool) -> __il::Gc<crate::System::Resources::ResourceSet> = "InternalGetResourceSet";
            ctor fn New_0();
            ctor fn New_Il2CppString_Assembly1(baseName: __il::Gc<__il::Il2CppString>, assembly: __il::Gc<crate::System::Reflection::Assembly>);
            inst fn OnDeserialized(ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnDeserializing(ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnSerializing(ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SetAppXConfiguration();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Assembly1(baseName: __il::Gc<__il::Il2CppString>, assembly: __il::Gc<crate::System::Reflection::Assembly>) = ".ctor";
            virtual(4) fn get_BaseName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_FallbackLocation() -> crate::System::Resources::UltimateResourceFallbackLocation;
        }
    }
}
#[cfg(feature = "cordl_class_System+Resources+ResourceManager+CultureNameResourceSetPair")]
cordl_type! {
    #[il2cpp("System.Resources", "ResourceManager/CultureNameResourceSetPair", feature = "System+Resources+ResourceManager+CultureNameResourceSetPair")]
    class ResourceManager_CultureNameResourceSetPair: __il::Il2CppObject {
        fields {
            pub lastCultureName: __il::Gc<__il::Il2CppString>,
            pub lastResourceSet: __il::Gc<crate::System::Resources::ResourceSet>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Resources+ResourceManager+ResourceManagerMediator")]
cordl_type! {
    #[il2cpp("System.Resources", "ResourceManager/ResourceManagerMediator", feature = "System+Resources+ResourceManager+ResourceManagerMediator")]
    class ResourceManager_ResourceManagerMediator: __il::Il2CppObject {
        fields {
            pub _rm: __il::Gc<crate::System::Resources::ResourceManager>,
        }
        methods {
            inst fn GetResourceFileName(culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(rm: __il::Gc<crate::System::Resources::ResourceManager>);
            inst fn ObtainSatelliteContractVersion(a: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<crate::System::Version>;
            inst fn _ctor(rm: __il::Gc<crate::System::Resources::ResourceManager>) = ".ctor";
            inst fn get_BaseName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_BaseNameField() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CallingAssembly() -> __il::Gc<crate::System::Reflection::RuntimeAssembly>;
            inst fn get_FallbackLoc() -> crate::System::Resources::UltimateResourceFallbackLocation;
            inst fn get_LocationInfo() -> __il::Gc<crate::System::Type>;
            inst fn get_LookedForSatelliteContractVersion() -> bool;
            inst fn get_MainAssembly() -> __il::Gc<crate::System::Reflection::RuntimeAssembly>;
            inst fn get_ModuleDir() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NeutralResourcesCulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_SatelliteContractVersion() -> __il::Gc<crate::System::Version>;
            inst fn get_UserResourceSet() -> __il::Gc<crate::System::Type>;
            inst fn set_LookedForSatelliteContractVersion(value: bool);
            inst fn set_SatelliteContractVersion(value: __il::Gc<crate::System::Version>);
        }
    }
}
