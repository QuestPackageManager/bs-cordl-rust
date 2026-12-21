use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+ManifestBasedResourceGroveler")]
cordl_type! {
    #[il2cpp("System.Resources", "ManifestBasedResourceGroveler", feature = "System+Resources+ManifestBasedResourceGroveler")]
    class ManifestBasedResourceGroveler: __il::Il2CppObject {
        implements {
            crate::System::Resources::IResourceGroveler,
        }
        fields {
            pub _mediator: __il::Gc<crate::System::Resources::ResourceManager_ResourceManagerMediator>,
        }
        methods {
            inst fn CanUseDefaultResourceClasses(readerTypeName: __il::Gc<__il::Il2CppString>, resSetTypeName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CaseInsensitiveManifestResourceStreamLookup(satellite: __il::Gc<crate::System::Reflection::RuntimeAssembly>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::Stream>;
            inst fn CreateResourceSet(store: __il::Gc<crate::System::IO::Stream>, assembly: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<crate::System::Resources::ResourceSet>;
            inst fn GetManifestResourceStream(satellite: __il::Gc<crate::System::Reflection::RuntimeAssembly>, fileName: __il::Gc<__il::Il2CppString>, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::IO::Stream>;
            static fn GetNeutralResourcesLanguage(a: __il::Gc<crate::System::Reflection::Assembly>, fallbackLocation: __il::ByRefMut<crate::System::Resources::UltimateResourceFallbackLocation>) -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn GetNeutralResourcesLanguageAttribute(assembly: __il::Gc<crate::System::Reflection::Assembly>, cultureName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, fallbackLocation: __il::ByRefMut<i16>) -> bool;
            inst fn GetSatelliteAssembly(lookForCulture: __il::Gc<crate::System::Globalization::CultureInfo>, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Reflection::RuntimeAssembly>;
            inst fn GetSatelliteAssemblyName() -> __il::Gc<__il::Il2CppString>;
            inst fn GrovelForResourceSet(culture: __il::Gc<crate::System::Globalization::CultureInfo>, localResourceSets: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Resources::ResourceSet>>>, tryParents: bool, createIfNotExists: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Resources::ResourceSet>;
            inst fn HandleResourceStreamMissing(fileName: __il::Gc<__il::Il2CppString>);
            inst fn HandleSatelliteMissing();
            ctor fn New(mediator: __il::Gc<crate::System::Resources::ResourceManager_ResourceManagerMediator>);
            inst fn UltimateFallbackFixup(lookForCulture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn _ctor(mediator: __il::Gc<crate::System::Resources::ResourceManager_ResourceManagerMediator>) = ".ctor";
        }
    }
}
