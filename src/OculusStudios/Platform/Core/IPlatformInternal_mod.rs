use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+IPlatformInternal")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "IPlatformInternal", feature = "OculusStudios+Platform+Core+IPlatformInternal")]
    interface IPlatformInternal, contract = IPlatformInternal_Methods {
        methods {
            virtual(0) fn InitializeAsync(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}
