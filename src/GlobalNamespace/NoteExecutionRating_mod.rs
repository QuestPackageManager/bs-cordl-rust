use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteExecutionRating")]
cordl_type! {
    #[il2cpp("", "NoteExecutionRating", feature = "NoteExecutionRating")]
    class NoteExecutionRating: crate::GlobalNamespace::BeatmapObjectExecutionRating, fields_at = 0x14 {
        fields {
            pub rating: crate::GlobalNamespace::NoteExecutionRating_Rating,
            pub cutScore: i32,
            pub beforeCutScore: i32,
            pub centerDistanceCutScore: i32,
            pub afterCutScore: i32,
            pub scoringType: crate::GlobalNamespace::NoteData_ScoringType,
        }
        types {
            #[cfg(feature = "NoteExecutionRating+Rating")]
            pub Rating = crate::GlobalNamespace::NoteExecutionRating_Rating;
        }
        methods {
            ctor fn New(_cordl_time: f32, scoringType: crate::GlobalNamespace::NoteData_ScoringType, rating: crate::GlobalNamespace::NoteExecutionRating_Rating, cutScore: i32, beforeCutScore: i32, centerDistanceCutScore: i32, afterCutScore: i32);
            inst fn _ctor(_cordl_time: f32, scoringType: crate::GlobalNamespace::NoteData_ScoringType, rating: crate::GlobalNamespace::NoteExecutionRating_Rating, cutScore: i32, beforeCutScore: i32, centerDistanceCutScore: i32, afterCutScore: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_NoteExecutionRating+Rating")]
cordl_type! {
    #[il2cpp("", "NoteExecutionRating/Rating")]
    enum NoteExecutionRating_Rating: i32 {
        BadCut = 2i32,
        GoodCut = 0i32,
        Miss = 1i32,
    }
}
