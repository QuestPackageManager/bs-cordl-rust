use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InMultiplayerRichPresenceData")]
cordl_type! {
    #[il2cpp("", "InMultiplayerRichPresenceData", feature = "InMultiplayerRichPresenceData")]
    class InMultiplayerRichPresenceData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMultiplayerRichPresenceData,
            crate::GlobalNamespace::IRichPresenceData,
        }
        fields {
            pub _apiName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _localizedDescription_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _multiplayerSecret_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _atMaxPartySize_k__BackingField: bool,
            pub _canInvite_k__BackingField: bool,
        }
        consts {
            kInMultiplayerLobbyRichPresenceLocalizationKey: &'static str = "IN_MULTIPLAYER_LOBBY_PRESENCE";
        }
        methods {
            ctor fn New(multiplayerSecret: __il::Gc<__il::Il2CppString>, canInvite: bool, atMaxPartySize: bool);
            inst fn _ctor(multiplayerSecret: __il::Gc<__il::Il2CppString>, canInvite: bool, atMaxPartySize: bool) = ".ctor";
            inst fn get_apiName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_atMaxPartySize() -> bool;
            inst fn get_canInvite() -> bool;
            inst fn get_isJoinable() -> bool;
            inst fn get_localizedDescription() -> __il::Gc<__il::Il2CppString>;
            inst fn get_multiplayerSecret() -> __il::Gc<__il::Il2CppString>;
            inst fn set_apiName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_atMaxPartySize(value: bool);
            inst fn set_canInvite(value: bool);
            inst fn set_localizedDescription(value: __il::Gc<__il::Il2CppString>);
            inst fn set_multiplayerSecret(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
