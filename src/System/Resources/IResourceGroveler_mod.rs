use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+IResourceGroveler")]
cordl_type! {
    #[il2cpp("System.Resources", "IResourceGroveler", feature = "System+Resources+IResourceGroveler")]
    interface IResourceGroveler, contract = IResourceGroveler_Methods {
        methods {
            virtual(0) fn GrovelForResourceSet(culture: __il::Gc<crate::System::Globalization::CultureInfo>, localResourceSets: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Resources::ResourceSet>>>, tryParents: bool, createIfNotExists: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Resources::ResourceSet>;
        }
    }
}
