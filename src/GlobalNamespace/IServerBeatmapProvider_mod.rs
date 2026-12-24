use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IServerBeatmapProvider")]
cordl_type! {
    #[il2cpp("", "IServerBeatmapProvider", feature = "IServerBeatmapProvider")]
    interface IServerBeatmapProvider, contract = IServerBeatmapProvider_Methods {
        methods {
            virtual(2) fn GetBeatmapDurationMs(beatmapKeySerializable: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>) -> i32;
            virtual(1) fn SelectBeatmapFromSuggestionsWithSelectionMaskAndOwnedSongPacks(playerCount: i32, beatmapsSuggestedByPlayers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>, selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, playerOwnedSongPacks: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::SongPackMask>>) -> __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>;
            virtual(0) fn VerifyBeatmapForSelectionMask(beatmapKeySerializable: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask) -> bool;
        }
    }
}
