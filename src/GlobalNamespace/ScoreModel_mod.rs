use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScoreModel")]
cordl_type! {
    #[il2cpp("", "ScoreModel", feature = "ScoreModel")]
    class ScoreModel: __il::Il2CppObject {
        consts {
            kMaxAfterCutScore: i32 = 30i32;
            kMaxBeforeCutScore: i32 = 70i32;
            kMaxCenterDistanceCutScore: i32 = 15i32;
            kMaxDistanceForDistanceToCenterScore: f32 = 0.3f32;
            kMaxMultiplier: i32 = 8i32;
        }
        types {
            #[cfg(feature = "ScoreModel+MaxScoreCounterElement")]
            pub MaxScoreCounterElement = crate::GlobalNamespace::ScoreModel_MaxScoreCounterElement;
            #[cfg(feature = "ScoreModel+NoteScoreDefinition")]
            pub NoteScoreDefinition = crate::GlobalNamespace::ScoreModel_NoteScoreDefinition;
        }
        methods {
            static fn ComputeMaxMultipliedScoreForBeatmap(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>) -> i32;
            static fn ComputeQuickInaccurateMaxMultipliedScoreForBeatmap(beatmapBasicData: __il::Gc<crate::GlobalNamespace::BeatmapBasicData>) -> i32;
            static fn GetModifiedScoreForGameplayModifiersScoreMultiplier(multipliedScore: i32, gameplayModifiersScoreMultiplier: f32) -> i32;
            static fn GetNoteScoreDefinition(scoringType: crate::GlobalNamespace::NoteData_ScoringType) -> __il::Gc<crate::GlobalNamespace::ScoreModel_NoteScoreDefinition>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ScoreModel+MaxScoreCounterElement")]
cordl_type! {
    #[il2cpp("", "ScoreModel/MaxScoreCounterElement", feature = "ScoreModel+MaxScoreCounterElement")]
    class ScoreModel_MaxScoreCounterElement: __il::Il2CppObject {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::GlobalNamespace::ScoreModel_MaxScoreCounterElement>>,
        }
        fields {
            pub noteScoreDefinition: __il::Gc<crate::GlobalNamespace::ScoreModel_NoteScoreDefinition>,
            pub _cordl_time: f32,
        }
        methods {
            inst fn CompareTo(other: __il::Gc<crate::GlobalNamespace::ScoreModel_MaxScoreCounterElement>) -> i32;
            ctor fn New(scoringType: crate::GlobalNamespace::NoteData_ScoringType, _cordl_time: f32);
            inst fn _ctor(scoringType: crate::GlobalNamespace::NoteData_ScoringType, _cordl_time: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ScoreModel+NoteScoreDefinition")]
cordl_type! {
    #[il2cpp("", "ScoreModel/NoteScoreDefinition", feature = "ScoreModel+NoteScoreDefinition")]
    class ScoreModel_NoteScoreDefinition: __il::Il2CppObject {
        fields {
            pub maxCenterDistanceCutScore: i32,
            pub minBeforeCutScore: i32,
            pub maxBeforeCutScore: i32,
            pub minAfterCutScore: i32,
            pub maxAfterCutScore: i32,
            pub fixedCutScore: i32,
        }
        methods {
            ctor fn New(maxCenterDistanceCutScore: i32, minBeforeCutScore: i32, maxBeforeCutScore: i32, minAfterCutScore: i32, maxAfterCutScore: i32, fixedCutScore: i32);
            inst fn _ctor(maxCenterDistanceCutScore: i32, minBeforeCutScore: i32, maxBeforeCutScore: i32, minAfterCutScore: i32, maxAfterCutScore: i32, fixedCutScore: i32) = ".ctor";
            inst fn get_executionOrder() -> i32;
            inst fn get_maxCutScore() -> i32;
        }
    }
}
