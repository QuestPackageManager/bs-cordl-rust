use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+MockedPlatformFactory")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "MockedPlatformFactory", feature = "OculusStudios+Platform+Core+MockedPlatformFactory")]
    class MockedPlatformFactory: __il::Il2CppObject {
        implements {
            crate::OculusStudios::Platform::Core::IPlatformFactory,
        }
        methods {
            static fn CreateAsync(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::OculusStudios::Platform::Core::IPlatform>>>;
            ctor fn New();
            inst fn OculusStudios_Platform_Core_IPlatformFactory_CreateAsync(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::OculusStudios::Platform::Core::IPlatform>>> = "OculusStudios.Platform.Core.IPlatformFactory.CreateAsync";
            inst fn _ctor() = ".ctor";
        }
    }
}
