use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoopBlockLevelGameplayAnalyticsEventsCache")]
cordl_type! {
    #[il2cpp("", "NoopBlockLevelGameplayAnalyticsEventsCache", feature = "NoopBlockLevelGameplayAnalyticsEventsCache")]
    class NoopBlockLevelGameplayAnalyticsEventsCache: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBlockLevelGameplayAnalyticsEventsCache,
        }
        methods {
            inst fn AddBadCut(beat: f32, failReason: crate::GlobalNamespace::NoteCutInfo_FailReason, colorType: crate::GlobalNamespace::ColorType, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, lineIndex: crate::System::Nullable_1<i32>, lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>);
            inst fn AddBlockMiss(beat: f32, colorType: crate::GlobalNamespace::ColorType, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, lineIndex: crate::System::Nullable_1<i32>, lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>);
            inst fn AddBombCut(beat: f32);
            inst fn AddGoodCut(beat: f32, score: f32, colorType: crate::GlobalNamespace::ColorType, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, lineIndex: crate::System::Nullable_1<i32>, lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>);
            inst fn AddObstacleHit(beat: f32, duration: f32);
            inst fn IsEmpty() -> bool;
            ctor fn New();
            inst fn SerializeJSON() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
