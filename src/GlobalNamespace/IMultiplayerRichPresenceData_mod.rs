use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMultiplayerRichPresenceData")]
cordl_type! {
    #[il2cpp("", "IMultiplayerRichPresenceData", feature = "IMultiplayerRichPresenceData")]
    interface IMultiplayerRichPresenceData, contract = IMultiplayerRichPresenceData_Methods {
        implements {
            crate::GlobalNamespace::IRichPresenceData,
        }
        methods {
            virtual(2) fn get_atMaxPartySize() -> bool;
            virtual(4) fn get_canInvite() -> bool;
            virtual(6) fn get_isJoinable() -> bool;
            virtual(0) fn get_multiplayerSecret() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn set_atMaxPartySize(value: bool);
            virtual(5) fn set_canInvite(value: bool);
            virtual(1) fn set_multiplayerSecret(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
