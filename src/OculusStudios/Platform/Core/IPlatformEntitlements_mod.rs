use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+IPlatformEntitlements")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "IPlatformEntitlements", feature = "OculusStudios+Platform+Core+IPlatformEntitlements")]
    interface IPlatformEntitlements, contract = IPlatformEntitlements_Methods {
        methods {
            virtual(0) fn GetAllProductsAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::OculusStudios::Platform::Core::Product>>>>>;
            virtual(1) fn RegisterNewProducts(productDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::OculusStudios::Platform::Core::IProductDefinition>>>);
        }
    }
}
