use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CoreMathUtils")]
cordl_type! {
    #[il2cpp("", "CoreMathUtils", feature = "CoreMathUtils")]
    class CoreMathUtils: __il::Il2CppObject {
        consts {
            kHalfJumpDistanceEpsilon: f32 = 0.001f32;
        }
        methods {
            static fn CalculateEffectiveHalfJumpDurationInBeats(halfJumpDurationInBeats: f32, noteJumpSpeed: f32, initNoteJumpSpeed: f32) -> f32;
            static fn CalculateHalfJumpDurationInBeats(startHalfJumpDurationInBeats: f32, maxHalfJumpDistance: f32, noteJumpMovementSpeed: f32, oneBeatDuration: f32, noteJumpStartBeatOffset: f32) -> f32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
