use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+IPlatformFactory")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "IPlatformFactory", feature = "OculusStudios+Platform+Core+IPlatformFactory")]
    interface IPlatformFactory, contract = IPlatformFactory_Methods {
        methods {
            virtual(0) fn CreateAsync(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::OculusStudios::Platform::Core::IPlatform>>>;
        }
    }
}
