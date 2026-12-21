use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CoreMathUtils")]
cordl_type! {
    #[il2cpp("", "CoreMathUtils", feature = "CoreMathUtils")]
    class CoreMathUtils: __il::Il2CppObject {
        consts {
            kHalfJumpDistanceEpsilon: f32 = 0.001f32;
        }
        methods {
            static fn CalculateHalfJumpDurationInBeats(startHalfJumpDurationInBeats: f32, maxHalfJumpDistance: f32, noteJumpMovementSpeed: f32, oneBeatDuration: f32, noteJumpStartBeatOffset: f32) -> f32;
            ctor fn New();
            static fn __CalculateHalfJumpDurationInBeatsV1(startHalfJumpDurationInBeats: f32, maxHalfJumpDistance: f32, noteJumpMovementSpeed: f32, oneBeatDuration: f32, minHalfJumpDistance: f32) -> i32;
            static fn __CalculateHalfJumpDurationInBeatsV2(startHalfJumpDurationInBeats: f32, maxHalfJumpDistance: f32, noteJumpMovementSpeed: f32, oneBeatDuration: f32, noteJumpStartBeatOffset: f32) -> f32;
            inst fn _ctor() = ".ctor";
        }
    }
}
