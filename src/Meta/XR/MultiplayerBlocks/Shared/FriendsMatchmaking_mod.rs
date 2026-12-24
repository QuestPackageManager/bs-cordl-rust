use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+FriendsMatchmaking")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "FriendsMatchmaking", feature = "Meta+XR+MultiplayerBlocks+Shared+FriendsMatchmaking")]
    class FriendsMatchmaking: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub destinationApi: __il::Gc<__il::Il2CppString>,
            pub inviteMessage: __il::Gc<__il::Il2CppString>,
            pub maxRetries: u32,
            pub onMatchRequestFound: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult>>,
            pub onInvitationsSent: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LaunchInvitePanelFlowResult>>>>>,
            pub onLeaveIntentReceived: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::GroupPresenceLeaveIntent>>>>>,
            pub _customMatchmaking: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking>,
        }
        consts {
            DebugCategory: &'static str = "Friends Matchmaking";
        }
        methods {
            inst fn Awake();
            static fn ClearGroupPresence() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Oculus::Platform::Message>>>;
            virtual(6) fn ClearGroupPresenceCallback();
            virtual(8) fn GetGroupPresenceOptions(roomId: __il::Gc<__il::Il2CppString>, roomPassword: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::GroupPresenceOptions>;
            virtual(5) fn JoinRoom(roomId: __il::Gc<__il::Il2CppString>, roomPassword: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn LaunchFriendsInvitePanel();
            inst fn LaunchFriendsInvitePanelAsync(inviteOptions: __il::Gc<crate::Oculus::Platform::InviteOptions>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::InvitePanelResultInfo>>>>>;
            inst fn LaunchRosterPanel();
            inst fn LaunchRosterPanelAsync(rosterOptions: __il::Gc<crate::Oculus::Platform::RosterOptions>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Oculus::Platform::Message>>>;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnEntitlementFinished(info: crate::Meta::XR::MultiplayerBlocks::Shared::PlatformInfo);
            inst fn OnInvitationsSent(message: __il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LaunchInvitePanelFlowResult>>>);
            virtual(7) fn OnJoinIntentReceived(message: __il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::GroupPresenceJoinIntent>>>);
            inst fn OnLeaveIntentNotification(message: __il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::GroupPresenceLeaveIntent>>>);
            virtual(4) fn OnRoomOperationResult(result: crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult);
            inst fn RegisterGameRoom(roomId: __il::Gc<__il::Il2CppString>, roomPassword: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn SetGroupPresence(groupPresenceOptions: __il::Gc<crate::Oculus::Platform::GroupPresenceOptions>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Oculus::Platform::Message>>>;
            inst fn _ctor() = ".ctor";
            inst fn get_DestinationApi() -> __il::Gc<__il::Il2CppString>;
            inst fn get_InviteMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MaxRetries() -> u32;
            inst fn set_DestinationApi(value: __il::Gc<__il::Il2CppString>);
            inst fn set_InviteMessage(value: __il::Gc<__il::Il2CppString>);
            inst fn set_MaxRetries(value: u32);
        }
    }
}
