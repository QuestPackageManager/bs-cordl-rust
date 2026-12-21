use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformUpdater")]
cordl_type! {
    #[il2cpp("", "PlatformUpdater", feature = "PlatformUpdater")]
    class PlatformUpdater: __il::Il2CppObject {
        implements {
            crate::Zenject::ITickable,
        }
        fields {
            pub platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
        }
        methods {
            ctor fn New(platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>);
            inst fn Tick();
            inst fn _ctor(platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>) = ".ctor";
        }
    }
}
