use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataTransformHelper")]
cordl_type! {
    #[il2cpp("", "BeatmapDataTransformHelper", feature = "BeatmapDataTransformHelper")]
    class BeatmapDataTransformHelper: __il::Il2CppObject {
        methods {
            static fn AddTestBurstSlider(_cordl_time: f32, beat: f32, duration: f32, headRotation: i32, headLineIndex: i32, headNoteLineLayer: crate::GlobalNamespace::NoteLineLayer, headCutDirection: crate::GlobalNamespace::NoteCutDirection, tailRotation: i32, tailLineIndex: i32, tailNoteLineLayer: crate::GlobalNamespace::NoteLineLayer, tailCutDirection: crate::GlobalNamespace::NoteCutDirection, sliceCount: i32, squishAmount: f32, beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>);
            static fn AddTestSlider(_cordl_time: f32, beat: f32, duration: f32, headRotation: i32, headLineIndex: i32, headNoteLineLayer: crate::GlobalNamespace::NoteLineLayer, headCutDirection: crate::GlobalNamespace::NoteCutDirection, headControlPointLength: f32, tailRotation: i32, tailLineIndex: i32, tailNoteLineLayer: crate::GlobalNamespace::NoteLineLayer, tailCutDirection: crate::GlobalNamespace::NoteCutDirection, tailControlPointLength: f32, hasHeadNote: bool, hasTailNote: bool, beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>);
            static fn CreateTransformedBeatmapData(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, leftHanded: bool, environmentEffectsFilterPreset: crate::GlobalNamespace::EnvironmentEffectsFilterPreset, environmentIntensityReductionOptions: __il::Gc<crate::GlobalNamespace::EnvironmentIntensityReductionOptions>, settings: __il::ByRef<crate::BeatSaber::Settings::Settings>) -> __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>;
            static fn IsObstaclesMergingNeeded(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, screenDisplacementEffectsEnabled: bool) -> bool;
        }
    }
}
