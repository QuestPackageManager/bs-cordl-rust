use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+MockedEntitlements")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "MockedEntitlements", feature = "OculusStudios+Platform+Core+MockedEntitlements")]
    class MockedEntitlements: __il::Il2CppObject {
        implements {
            crate::OculusStudios::Platform::Core::IPlatformEntitlements,
        }
        fields {
            pub logger: __il::Gc<crate::OculusStudios::Platform::Core::IPlatformLogger>,
            pub productDefinitions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::Platform::Core::IProductDefinition>>>,
            pub productInstances: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::Platform::Core::Product>>>,
        }
        consts {
            VENDOR: crate::OculusStudios::Platform::Core::Vendor = <crate::OculusStudios::Platform::Core::Vendor>::Meta;
        }
        methods {
            inst fn GetAllProductsAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::OculusStudios::Platform::Core::Product>>>>>;
            ctor fn New(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>);
            inst fn RegisterNewProducts(productDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::OculusStudios::Platform::Core::IProductDefinition>>>);
            inst fn _ctor(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>) = ".ctor";
        }
    }
}
