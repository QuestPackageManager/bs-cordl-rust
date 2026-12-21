use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+FileBasedResourceGroveler")]
cordl_type! {
    #[il2cpp("System.Resources", "FileBasedResourceGroveler", feature = "System+Resources+FileBasedResourceGroveler")]
    class FileBasedResourceGroveler: __il::Il2CppObject {
        implements {
            crate::System::Resources::IResourceGroveler,
        }
        fields {
            pub _mediator: __il::Gc<crate::System::Resources::ResourceManager_ResourceManagerMediator>,
        }
        methods {
            inst fn CreateResourceSet(file: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Resources::ResourceSet>;
            inst fn FindResourceFile(culture: __il::Gc<crate::System::Globalization::CultureInfo>, fileName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GrovelForResourceSet(culture: __il::Gc<crate::System::Globalization::CultureInfo>, localResourceSets: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Resources::ResourceSet>>>, tryParents: bool, createIfNotExists: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Resources::ResourceSet>;
            ctor fn New(mediator: __il::Gc<crate::System::Resources::ResourceManager_ResourceManagerMediator>);
            inst fn _ctor(mediator: __il::Gc<crate::System::Resources::ResourceManager_ResourceManagerMediator>) = ".ctor";
        }
    }
}
