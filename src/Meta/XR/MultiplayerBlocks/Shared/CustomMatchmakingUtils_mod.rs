use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+CustomMatchmakingUtils")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "CustomMatchmakingUtils", feature = "Meta+XR+MultiplayerBlocks+Shared+CustomMatchmakingUtils")]
    class CustomMatchmakingUtils: __il::Il2CppObject {
        methods {
            static fn DecodeMatchInfoWithStruct(matchInfoString: __il::Gc<__il::Il2CppString>) -> crate::Meta::XR::MultiplayerBlocks::Shared::MatchInfo;
            static fn EncodeMatchInfoToSessionId(roomId: __il::Gc<__il::Il2CppString>, roomPassword: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn EncodeMatchInfoWithStruct(roomId: __il::Gc<__il::Il2CppString>, roomPassword: __il::Gc<__il::Il2CppString>, extra: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ExtractMatchInfoFromSessionId(matchSessionId: __il::Gc<__il::Il2CppString>) -> crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>;
        }
    }
}
