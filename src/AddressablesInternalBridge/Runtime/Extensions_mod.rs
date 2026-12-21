use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AddressablesInternalBridge+Runtime+Extensions")]
cordl_type! {
    #[il2cpp("AddressablesInternalBridge.Runtime", "Extensions", feature = "AddressablesInternalBridge+Runtime+Extensions")]
    class Extensions: __il::Il2CppObject {
        methods {
            static fn GetCatalogLocationData(locatorId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::AddressablesInternalBridge::Runtime::CatalogLocationData>;
            static fn GetUpdateableCatalogLocationDatas() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::AddressablesInternalBridge::Runtime::CatalogLocationData>>>;
        }
    }
}
