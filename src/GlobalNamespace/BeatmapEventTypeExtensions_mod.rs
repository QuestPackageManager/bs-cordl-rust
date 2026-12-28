use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventTypeExtensions")]
cordl_type! {
    #[il2cpp("", "BeatmapEventTypeExtensions", feature = "BeatmapEventTypeExtensions")]
    class BeatmapEventTypeExtensions: __il::Il2CppObject {
        consts {
            kColorBoost: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event5;
            kCompressExpand: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event9;
            kExtraLights1: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event6;
            kExtraLights2: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event7;
            kLegacyEarlySpawnRotation: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event14;
            kLegacyLateSpawnRotation: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event15;
            kLights1: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event0;
            kLights2: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event1;
            kLights3: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event2;
            kLights4: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event3;
            kLights5: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event4;
            kNoteJumpMovementSpeedChange: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::NoteJumpMovementSpeedChange;
            kRotateRings: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Event8;
        }
        methods {
            static fn IsCoreLightIntensityChangeEvent(basicBeatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType) -> bool;
            static fn IsLightIntensityChangeEvent(basicBeatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType) -> bool;
        }
    }
}
