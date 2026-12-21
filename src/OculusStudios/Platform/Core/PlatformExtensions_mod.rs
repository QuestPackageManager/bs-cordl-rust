use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+PlatformExtensions")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "PlatformExtensions", feature = "OculusStudios+Platform+Core+PlatformExtensions")]
    class PlatformExtensions: __il::Il2CppObject {
        methods {
            static fn SetRichPresenceStatus<T>(platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>);
        }
    }
}
