use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+GroupPresence")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "GroupPresence", feature = "Oculus+Platform+GroupPresence")]
    class GroupPresence: __il::Il2CppObject {
        methods {
            static fn Clear() -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn GetInvitableUsers(options: __il::Gc<crate::Oculus::Platform::InviteOptions>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::UserList>>>;
            static fn GetNextApplicationInviteListPage(list: __il::Gc<crate::Oculus::Platform::Models::ApplicationInviteList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ApplicationInviteList>>>;
            static fn GetSentInvites() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ApplicationInviteList>>>;
            static fn LaunchInvitePanel(options: __il::Gc<crate::Oculus::Platform::InviteOptions>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::InvitePanelResultInfo>>>;
            static fn LaunchMultiplayerErrorDialog(options: __il::Gc<crate::Oculus::Platform::MultiplayerErrorOptions>) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn LaunchRejoinDialog(lobby_session_id: __il::Gc<__il::Il2CppString>, match_session_id: __il::Gc<__il::Il2CppString>, destination_api_name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::RejoinDialogResult>>>;
            static fn LaunchRosterPanel(options: __il::Gc<crate::Oculus::Platform::RosterOptions>) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn SendInvites(userIDs: __il::Gc<__il::Il2CppArray<u64>>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::SendInvitesResult>>>;
            static fn Set(groupPresenceOptions: __il::Gc<crate::Oculus::Platform::GroupPresenceOptions>) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn SetDeeplinkMessageOverride(deeplink_message: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn SetDestination(api_name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn SetInvitationsSentNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::LaunchInvitePanelFlowResult>>>);
            static fn SetIsJoinable(is_joinable: bool) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn SetJoinIntentReceivedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::GroupPresenceJoinIntent>>>);
            static fn SetLeaveIntentReceivedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::GroupPresenceLeaveIntent>>>);
            static fn SetLobbySession(id: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn SetMatchSession(id: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request>;
        }
    }
}
