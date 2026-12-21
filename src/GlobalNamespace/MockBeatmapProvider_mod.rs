use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockBeatmapProvider")]
cordl_type! {
    #[il2cpp("", "MockBeatmapProvider", feature = "MockBeatmapProvider")]
    class MockBeatmapProvider: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IServerBeatmapProvider,
        }
        fields {
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
        }
        methods {
            inst fn Dispose();
            inst fn GetBeatmapDurationMs(beatmapKeySerializable: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>) -> i32;
            ctor fn New(beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>);
            inst fn SelectBeatmapFromSuggestionsWithSelectionMaskAndOwnedSongPacks(playerCount: i32, suggestedBeatmaps: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>, selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, ownedSongPacks: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::SongPackMask>>) -> __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>;
            inst fn VerifyBeatmapForSelectionMask(beatmapKeySerializable: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask) -> bool;
            inst fn _ctor(beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>) = ".ctor";
        }
    }
}
