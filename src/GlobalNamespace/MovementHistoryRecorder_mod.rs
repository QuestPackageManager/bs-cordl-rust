use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MovementHistoryRecorder")]
cordl_type! {
    #[il2cpp("", "MovementHistoryRecorder", feature = "MovementHistoryRecorder")]
    class MovementHistoryRecorder: __il::Il2CppObject {
        fields {
            pub _averagingValueRecorer: __il::Gc<crate::GlobalNamespace::AveragingValueRecorder>,
            pub _increaseSpeed: f32,
            pub _decreaseSpeed: f32,
            pub _accum: f32,
        }
        methods {
            inst fn AddMovement(distance: f32);
            inst fn ManualUpdate(deltaTime: f32);
            ctor fn New(averageWindowDuration: f32, historyValuesPerSecond: f32, increaseSpeed: f32, decreaseSpeed: f32);
            inst fn _ctor(averageWindowDuration: f32, historyValuesPerSecond: f32, increaseSpeed: f32, decreaseSpeed: f32) = ".ctor";
            inst fn get_averagingValueRecorer() -> __il::Gc<crate::GlobalNamespace::AveragingValueRecorder>;
        }
    }
}
