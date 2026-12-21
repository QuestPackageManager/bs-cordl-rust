use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberNetworkConstants")]
cordl_type! {
    #[il2cpp("", "BeatSaberNetworkConstants", feature = "BeatSaberNetworkConstants")]
    class BeatSaberNetworkConstants: __il::Il2CppObject {
        consts {
            dedicatedServerState: &'static str = "dedicated_server";
            finishedLevel: &'static str = "finished_level";
            isActive: &'static str = "is_active";
            wantsToPlayNextLevel: &'static str = "wants_to_play_next_level";
            wasActiveAtLevelStart: &'static str = "was_active_at_level_start";
        }
    }
}
