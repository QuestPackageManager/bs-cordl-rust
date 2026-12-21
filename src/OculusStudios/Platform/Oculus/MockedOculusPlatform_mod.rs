use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Oculus+MockedOculusPlatform")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Oculus", "MockedOculusPlatform", feature = "OculusStudios+Platform+Oculus+MockedOculusPlatform")]
    class MockedOculusPlatform: crate::OculusStudios::Platform::Core::MockedPlatform {
        implements {
            crate::OculusStudios::Platform::Core::IPlatformInternal,
        }
        fields {
            pub _user: __il::Gc<crate::OculusStudios::Platform::Oculus::MockedPlatformUser>,
        }
        methods {
            ctor fn New();
            inst fn OculusStudios_Platform_Core_IPlatformInternal_InitializeAsync(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "OculusStudios.Platform.Core.IPlatformInternal.InitializeAsync";
            inst fn _ctor() = ".ctor";
            virtual(19) fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn get_key() -> __il::Gc<__il::Il2CppString>;
            virtual(22) fn get_user() -> __il::Gc<crate::OculusStudios::Platform::Core::IPlatformUser>;
            virtual(21) fn get_vendor() -> crate::OculusStudios::Platform::Core::Vendor;
        }
    }
}
