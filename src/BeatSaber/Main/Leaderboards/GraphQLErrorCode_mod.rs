use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+Leaderboards+GraphQLErrorCode")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "GraphQLErrorCode", feature = "BeatSaber+Main+Leaderboards+GraphQLErrorCode")]
    class GraphQLErrorCode: __il::Il2CppObject {
        consts {
            BEAT_GAMES__CLIENT_VERSION_DEPRECATED: i32 = 3789024i32;
            BEAT_GAMES__GLOBAL_KILL_SWITCH_ON: i32 = 3789003i32;
            BEAT_GAMES__ONBOARDING_EXPERIENCE_FROM_WRONG_DATA_ENVIRONMENT: i32 = 3789034i32;
            BEAT_GAMES__SCHEDULE_CONFLICTING_CONTENT_VERSIONS_WITH_SAME_MINIMUM_CLIENT_VERSION: i32 = 3789036i32;
            BEAT_GAMES__SUBMIT_BEATMAP_ATTEMPT_KILL_SWITCH_ON: i32 = 3789007i32;
            BEAT_GAMES__UNSUPPORTED_FIELD_TYPE_FOR_STRING_SERIALIZATION: i32 = 3789021i32;
            BEAT_GAMES__UPSERT_LEADERBOARD_ENTRY_KILLSWITCH_ON: i32 = 3789025i32;
            BEAT_GAMES__USER_IS_DELETED: i32 = 3789026i32;
            MAX_ERROR_CODE: i32 = 3789040i32;
            MIN_ERROR_CODE: i32 = 3789003i32;
        }
        methods {
            static fn IsBeatGamesErrorCode_Il2CppString0(code: __il::Gc<__il::Il2CppString>) -> bool = "IsBeatGamesErrorCode";
            static fn IsBeatGamesErrorCode_i32_1(code: i32) -> bool = "IsBeatGamesErrorCode";
        }
    }
}
