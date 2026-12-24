use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBlockLevelGameplayAnalyticsEventsCache")]
cordl_type! {
    #[il2cpp("", "IBlockLevelGameplayAnalyticsEventsCache", feature = "IBlockLevelGameplayAnalyticsEventsCache")]
    interface IBlockLevelGameplayAnalyticsEventsCache, contract = IBlockLevelGameplayAnalyticsEventsCache_Methods {
        methods {
            virtual(1) fn AddBadCut(beat: f32, failReason: crate::GlobalNamespace::NoteCutInfo_FailReason, colorType: crate::GlobalNamespace::ColorType, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, lineIndex: crate::System::Nullable_1<i32>, lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>);
            virtual(2) fn AddBlockMiss(beat: f32, colorType: crate::GlobalNamespace::ColorType, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, lineIndex: crate::System::Nullable_1<i32>, lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>);
            virtual(3) fn AddBombCut(beat: f32);
            virtual(0) fn AddGoodCut(beat: f32, score: f32, colorType: crate::GlobalNamespace::ColorType, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, lineIndex: crate::System::Nullable_1<i32>, lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>);
            virtual(4) fn AddObstacleHit(beat: f32, duration: f32);
            virtual(6) fn IsEmpty() -> bool;
            virtual(5) fn SerializeJSON() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
