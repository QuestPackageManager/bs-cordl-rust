use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+MatchInfo")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "MatchInfo", feature = "Meta+XR+MultiplayerBlocks+Shared+MatchInfo")]
    struct MatchInfo {
        fields {
            pub RoomId: __il::Gc<__il::Il2CppString>,
            pub RoomPassword: __il::Gc<__il::Il2CppString>,
            pub Extra: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(roomId: __il::Gc<__il::Il2CppString>, roomPassword: __il::Gc<__il::Il2CppString>, extra: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
