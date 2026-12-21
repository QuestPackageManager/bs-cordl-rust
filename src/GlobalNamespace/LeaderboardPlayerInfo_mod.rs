use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LeaderboardPlayerInfo")]
cordl_type! {
    #[il2cpp("", "LeaderboardPlayerInfo", feature = "LeaderboardPlayerInfo")]
    class LeaderboardPlayerInfo: __il::Il2CppObject {
        fields {
            pub serverKey: __il::Gc<__il::Il2CppString>,
            pub _playerId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _playerName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _playerKey_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _authType_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _playerFriends_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _succeeded_k__BackingField: bool,
        }
        methods {
            ctor fn New(succeeded: bool, playerId: __il::Gc<__il::Il2CppString>, playerName: __il::Gc<__il::Il2CppString>, playerKey: __il::Gc<__il::Il2CppString>, authType: __il::Gc<__il::Il2CppString>, playerFriends: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(succeeded: bool, playerId: __il::Gc<__il::Il2CppString>, playerName: __il::Gc<__il::Il2CppString>, playerKey: __il::Gc<__il::Il2CppString>, authType: __il::Gc<__il::Il2CppString>, playerFriends: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_authType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_playerFriends() -> __il::Gc<__il::Il2CppString>;
            inst fn get_playerId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_playerKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_playerName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_succeeded() -> bool;
            inst fn set_authType(value: __il::Gc<__il::Il2CppString>);
            inst fn set_playerFriends(value: __il::Gc<__il::Il2CppString>);
            inst fn set_playerId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_playerKey(value: __il::Gc<__il::Il2CppString>);
            inst fn set_playerName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_succeeded(value: bool);
        }
    }
}
