use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+CustomMatchmaking")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "CustomMatchmaking", feature = "Meta+XR+MultiplayerBlocks+Shared+CustomMatchmaking")]
    class CustomMatchmaking: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub onRoomCreationFinished: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult>>,
            pub onRoomJoinFinished: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult>>,
            pub onRoomLeaveFinished: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
            pub lobbyName: __il::Gc<__il::Il2CppString>,
            pub isPrivate: bool,
            pub maxPlayersPerRoom: i32,
            pub isPasswordProtected: bool,
            pub MatchmakingBehaviour: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_ICustomMatchmakingBehaviour>,
        }
        consts {
            DebugCategory: &'static str = "Custom Matchmaking";
        }
        types {
            #[cfg(feature = "Meta+XR+MultiplayerBlocks+Shared+CustomMatchmaking+ICustomMatchmakingBehaviour")]
            ICustomMatchmakingBehaviour = crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_ICustomMatchmakingBehaviour;
            #[cfg(feature = "Meta+XR+MultiplayerBlocks+Shared+CustomMatchmaking+RoomCreationOptions")]
            pub RoomCreationOptions = crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomCreationOptions;
            #[cfg(feature = "Meta+XR+MultiplayerBlocks+Shared+CustomMatchmaking+RoomOperationResult")]
            pub RoomOperationResult = crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult;
        }
        methods {
            inst fn CreateRoom_0() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult>> = "CreateRoom";
            inst fn CreateRoom_CustomMatchmaking_RoomCreationOptions1(options: crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomCreationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult>> = "CreateRoom";
            virtual(4) fn GenerateRoomPassword() -> __il::Gc<__il::Il2CppString>;
            inst fn JoinOpenRoom(roomLobby: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult>>;
            inst fn JoinRoom(roomToken: __il::Gc<__il::Il2CppString>, roomPassword: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult>>;
            inst fn LeaveRoom();
            ctor fn New();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
            inst fn get_ConnectedRoomToken() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsConnected() -> bool;
            inst fn get_IsPasswordProtected() -> bool;
            inst fn get_IsPrivate() -> bool;
            inst fn get_LobbyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MaxPlayersPerRoom() -> i32;
            inst fn get_SupportsRoomPassword() -> bool;
            inst fn set_IsPasswordProtected(value: bool);
            inst fn set_IsPrivate(value: bool);
            inst fn set_LobbyName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_MaxPlayersPerRoom(value: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+CustomMatchmaking+ICustomMatchmakingBehaviour"
)]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "CustomMatchmaking/ICustomMatchmakingBehaviour", feature = "Meta+XR+MultiplayerBlocks+Shared+CustomMatchmaking+ICustomMatchmakingBehaviour")]
    interface CustomMatchmaking_ICustomMatchmakingBehaviour, contract = CustomMatchmaking_ICustomMatchmakingBehaviour_Methods {
        methods {
            virtual(0) fn CreateRoom(options: crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomCreationOptions) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult>>;
            virtual(2) fn JoinOpenRoom(lobbyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult>>;
            virtual(1) fn JoinRoom(roomToken: __il::Gc<__il::Il2CppString>, roomPassword: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult>>;
            virtual(3) fn LeaveRoom();
            virtual(5) fn get_ConnectedRoomToken() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn get_IsConnected() -> bool;
            virtual(6) fn get_SupportsRoomPassword() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+CustomMatchmaking+RoomCreationOptions"
)]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "CustomMatchmaking/RoomCreationOptions", feature = "Meta+XR+MultiplayerBlocks+Shared+CustomMatchmaking+RoomCreationOptions")]
    struct CustomMatchmaking_RoomCreationOptions {
        fields {
            pub RoomPassword: __il::Gc<__il::Il2CppString>,
            pub MaxPlayersPerRoom: i32,
            pub IsPrivate: bool,
            pub LobbyName: __il::Gc<__il::Il2CppString>,
        }
    }
}
#[cfg(
    feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+CustomMatchmaking+RoomOperationResult"
)]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "CustomMatchmaking/RoomOperationResult", feature = "Meta+XR+MultiplayerBlocks+Shared+CustomMatchmaking+RoomOperationResult")]
    struct CustomMatchmaking_RoomOperationResult {
        fields {
            pub ErrorMessage: __il::Gc<__il::Il2CppString>,
            pub RoomToken: __il::Gc<__il::Il2CppString>,
            pub RoomPassword: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn get_IsSuccess() -> bool;
        }
    }
}
