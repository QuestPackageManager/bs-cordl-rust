use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PredefinedSettings")]
cordl_type! {
    #[il2cpp("", "PredefinedSettings", feature = "PredefinedSettings")]
    class PredefinedSettings: __il::Il2CppObject {
        consts {
            kControllersPositionOffsetLimit: f32 = 0.1f32;
            kControllersRotationOffsetLimit: f32 = 180f32;
            kDefaultPlayerHeight: f32 = 1.8f32;
            kHeadPosToPlayerHeightOffset: f32 = 0.1f32;
            kMaxRoomDistanceFromCenterPerAxis: f32 = 4f32;
            kQuest120HzFramerate: i32 = 120i32;
        }
    }
}
