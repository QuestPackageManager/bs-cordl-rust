use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+PartyInfo")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "PartyInfo", feature = "OculusStudios+Platform+Core+PartyInfo")]
    struct PartyInfo {
        fields {
            pub _currentUsers_k__BackingField: u32,
            pub _maxUsers_k__BackingField: u32,
            pub _groupId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _joinKey_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(currentUsers: u32, maxUsers: u32, groupId: __il::Gc<__il::Il2CppString>, joinKey: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_currentUsers() -> u32;
            inst fn get_groupId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_joinKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_maxUsers() -> u32;
        }
    }
}
