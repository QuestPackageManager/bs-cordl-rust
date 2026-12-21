use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Core+GameLift+GetMultiplayerInstanceResponse")]
cordl_type! {
    #[il2cpp("BGNet.Core.GameLift", "GetMultiplayerInstanceResponse", feature = "BGNet+Core+GameLift+GetMultiplayerInstanceResponse")]
    struct GetMultiplayerInstanceResponse {
        fields {
            pub errorCode: crate::GlobalNamespace::MultiplayerPlacementErrorCode,
            pub playerSessionInfo: __il::Gc<crate::BGNet::Core::GameLift::PlayerSessionInfo>,
            pub pollIntervalMs: i32,
            pub ticketId: __il::Gc<__il::Il2CppString>,
            pub ticketStatus: __il::Gc<__il::Il2CppString>,
            pub placementId: __il::Gc<__il::Il2CppString>,
            pub placementStatus: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(errorCode: crate::GlobalNamespace::MultiplayerPlacementErrorCode, playerSessionInfo: __il::Gc<crate::BGNet::Core::GameLift::PlayerSessionInfo>, pollIntervalMs: i32, ticketId: __il::Gc<__il::Il2CppString>, ticketStatus: __il::Gc<__il::Il2CppString>, placementId: __il::Gc<__il::Il2CppString>, placementStatus: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
