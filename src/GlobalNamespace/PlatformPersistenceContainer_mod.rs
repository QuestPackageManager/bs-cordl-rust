use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformPersistenceContainer")]
cordl_type! {
    #[il2cpp("", "PlatformPersistenceContainer", feature = "PlatformPersistenceContainer")]
    class PlatformPersistenceContainer: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _platform_k__BackingField: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
        }
        methods {
            inst fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_platform() -> __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>;
            inst fn set_platform(value: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>);
        }
    }
}
