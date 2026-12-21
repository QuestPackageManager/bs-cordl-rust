use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataItemExecutionOrderConstants")]
cordl_type! {
    #[il2cpp("", "BeatmapDataItemExecutionOrderConstants", feature = "BeatmapDataItemExecutionOrderConstants")]
    class BeatmapDataItemExecutionOrderConstants: __il::Il2CppObject {
        consts {
            kBPMChangeBeatmapEventExecutionOrder: i32 = -1100i32;
            kCommonBeatmapEventExecutionOrder: i32 = -100i32;
            kCommonBeatmapObjectDataExecutionOrder: i32 = 100i32;
            kEarlySpawnRotationBeatmapEventExecutionOrder: i32 = -1000i32;
            kLateSpawnRotationBeatmapEventExecutionOrder: i32 = 1000i32;
            kNoteJumpSpeedBeatmapEventExecutionOrder: i32 = -1010i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
