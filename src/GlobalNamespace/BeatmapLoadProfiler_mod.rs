use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLoadProfiler")]
cordl_type! {
    #[il2cpp("", "BeatmapLoadProfiler", feature = "BeatmapLoadProfiler")]
    class BeatmapLoadProfiler: __il::Il2CppObject {
        consts {
            kEntitlementVersionStage: &'static str = "EntitlementVersion";
            kLoadBeatmapLevelDataStage: &'static str = "LoadBeatmapLevelData";
            kLoadLevelDataForTransformStage: &'static str = "LoadLevelDataForTransform";
            kLoadSongAudioClipStage: &'static str = "LoadSongAudioClip";
            kLogPrefix: &'static str = "[BeatmapLoadTime]";
            kParseSaveDataStage: &'static str = "ParseSaveData";
            kReadJsonFilesStage: &'static str = "ReadJsonFiles";
            kResolveVersionStage: &'static str = "ResolveVersion";
            kSniffVersionStage: &'static str = "SniffVersion";
            kTransformBeatmapDataStage: &'static str = "TransformBeatmapData";
        }
        methods {
            static fn BeginLoad(levelIdentity: __il::Gc<__il::Il2CppString>);
            static fn EndLoadAndLog();
            static fn MarkCacheOutcome(wasHit: bool, wasTaskAlreadyComplete: bool);
            static fn MarkStage(stage: __il::Gc<__il::Il2CppString>);
        }
    }
}
