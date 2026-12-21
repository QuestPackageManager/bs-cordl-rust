use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectAvoidanceYOffsetEvaluator")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectAvoidanceYOffsetEvaluator", feature = "BeatmapObjectAvoidanceYOffsetEvaluator")]
    class BeatmapObjectAvoidanceYOffsetEvaluator: __il::Il2CppObject {
        fields {
            pub _currentYJumpOffsetBufferEndIndex: i32,
            pub _jumpDurationToDesiredZPosition: f32,
            pub _yJumpOffsetBuffer: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapObjectAvoidanceYOffsetEvaluator_BufferData>>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _jumpOffsetYProvider: __il::Gc<crate::GlobalNamespace::IJumpOffsetYProvider>,
        }
        consts {
            kYJumpOffsetBufferLength: i32 = 2000i32;
            kYJumpOffsetBufferSongTimeInitValue: f32 = -1000f32;
        }
        types {
            #[cfg(feature = "BeatmapObjectAvoidanceYOffsetEvaluator+BufferData")]
            pub BufferData = crate::GlobalNamespace::BeatmapObjectAvoidanceYOffsetEvaluator_BufferData;
        }
        methods {
            inst fn GetJumpOffsetYAtJumpStartSongTime(lastDeltaTime: f32) -> f32;
            inst fn ManualUpdate();
            ctor fn New(audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, jumpOffsetYProvider: __il::Gc<crate::GlobalNamespace::IJumpOffsetYProvider>, variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>, moveToPlayerHeadTParam: f32);
            inst fn _ctor(audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, jumpOffsetYProvider: __il::Gc<crate::GlobalNamespace::IJumpOffsetYProvider>, variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>, moveToPlayerHeadTParam: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapObjectAvoidanceYOffsetEvaluator+BufferData")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectAvoidanceYOffsetEvaluator/BufferData", feature = "BeatmapObjectAvoidanceYOffsetEvaluator+BufferData")]
    struct BeatmapObjectAvoidanceYOffsetEvaluator_BufferData {
        fields {
            pub songTime: f32,
            pub yOffset: f32,
        }
        methods {
            inst fn _ctor(songTime: f32, yOffset: f32) = ".ctor";
        }
    }
}
