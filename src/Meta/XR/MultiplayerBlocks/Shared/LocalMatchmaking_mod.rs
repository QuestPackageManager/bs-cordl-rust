use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+LocalMatchmaking")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "LocalMatchmaking", feature = "Meta+XR+MultiplayerBlocks+Shared+LocalMatchmaking")]
    class LocalMatchmaking: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub automaticHostOrJoin: bool,
            pub timeDiscoveringInSec: i32,
            pub _customMatchmaking: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking>,
            pub _discoveredLocalSessionAsGuest: bool,
        }
        methods {
            inst fn Awake();
            inst fn HostOrJoinSessionAutomatically();
            ctor fn New();
            inst fn OnColocationSessionFound(data: crate::GlobalNamespace::OVRColocationSession_Data);
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnRoomCreationFinished(result: crate::Meta::XR::MultiplayerBlocks::Shared::CustomMatchmaking_RoomOperationResult);
            static fn ReportDiscoverEvent(data: crate::GlobalNamespace::OVRColocationSession_Data);
            inst fn Start();
            static fn StartAdvertisingColocationSession(data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn StartAsGuest(stopAfterTimeout: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn StartAsHost() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn StartDiscoveringColocationSessions(onGroupFound: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRColocationSession_Data>>);
            static fn StopAdvertisingColocationSession();
            static fn StopDiscoveringColocationSessions(onGroupFound: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRColocationSession_Data>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
