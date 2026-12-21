use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+RichPresenceTimestamp")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "RichPresenceTimestamp", feature = "OculusStudios+Platform+Core+RichPresenceTimestamp")]
    struct RichPresenceTimestamp {
        fields {
            pub _timestamp_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _type_k__BackingField: crate::OculusStudios::Platform::Core::RichPresenceTimestampType,
        }
        methods {
            inst fn _ctor(timestamp: __il::Gc<__il::Il2CppString>, _cordl_type: crate::OculusStudios::Platform::Core::RichPresenceTimestampType) = ".ctor";
            inst fn get_timestamp() -> __il::Gc<__il::Il2CppString>;
            inst fn get_type() -> crate::OculusStudios::Platform::Core::RichPresenceTimestampType;
        }
    }
}
