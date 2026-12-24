use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INetworkPlayer")]
cordl_type! {
    #[il2cpp("", "INetworkPlayer", feature = "INetworkPlayer")]
    interface INetworkPlayer, contract = INetworkPlayer_Methods {
        methods {
            virtual(21) fn Block();
            virtual(14) fn Invite();
            virtual(9) fn Join_0() = "Join";
            virtual(11) fn Join_Il2CppString1(password: __il::Gc<__il::Il2CppString>) = "Join";
            virtual(17) fn Kick();
            virtual(19) fn Leave();
            virtual(25) fn SendInviteResponse(accept: bool);
            virtual(24) fn SendJoinResponse(accept: bool);
            virtual(23) fn Unblock();
            virtual(20) fn get_canBlock() -> bool;
            virtual(13) fn get_canInvite() -> bool;
            virtual(8) fn get_canJoin() -> bool;
            virtual(16) fn get_canKick() -> bool;
            virtual(18) fn get_canLeave() -> bool;
            virtual(22) fn get_canUnblock() -> bool;
            virtual(6) fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            virtual(5) fn get_connectedPlayer() -> __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>;
            virtual(3) fn get_currentPartySize() -> i32;
            virtual(2) fn get_isMe() -> bool;
            virtual(4) fn get_isMyPartyOwner() -> bool;
            virtual(15) fn get_isWaitingOnInvite() -> bool;
            virtual(12) fn get_isWaitingOnJoin() -> bool;
            virtual(10) fn get_requiresPassword() -> bool;
            virtual(7) fn get_selectionMask() -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
            virtual(0) fn get_userId() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
