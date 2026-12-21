use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+RichPresenceRuntimeInstance")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "RichPresenceRuntimeInstance", feature = "OculusStudios+Platform+Core+RichPresenceRuntimeInstance")]
    struct RichPresenceRuntimeInstance {
        fields {
            pub _definition_k__BackingField: __il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>,
            pub _state_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _partyInfo_k__BackingField: crate::System::Nullable_1<crate::OculusStudios::Platform::Core::PartyInfo>,
            pub _timestamp_k__BackingField: crate::System::Nullable_1<crate::OculusStudios::Platform::Core::RichPresenceTimestamp>,
        }
        methods {
            inst fn _ctor(definition: __il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, state: __il::Gc<__il::Il2CppString>, partyInfo: crate::System::Nullable_1<crate::OculusStudios::Platform::Core::PartyInfo>, timestamp: crate::System::Nullable_1<crate::OculusStudios::Platform::Core::RichPresenceTimestamp>) = ".ctor";
            inst fn get_definition() -> __il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>;
            inst fn get_partyInfo() -> crate::System::Nullable_1<crate::OculusStudios::Platform::Core::PartyInfo>;
            inst fn get_state() -> __il::Gc<__il::Il2CppString>;
            inst fn get_timestamp() -> crate::System::Nullable_1<crate::OculusStudios::Platform::Core::RichPresenceTimestamp>;
        }
    }
}
