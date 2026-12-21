use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteData")]
cordl_type! {
    #[il2cpp("", "NoteData", feature = "NoteData")]
    class NoteData: crate::GlobalNamespace::BeatmapObjectData {
        fields {
            pub _gameplayType_k__BackingField: crate::GlobalNamespace::NoteData_GameplayType,
            pub _scoringType_k__BackingField: crate::GlobalNamespace::NoteData_ScoringType,
            pub _colorType_k__BackingField: crate::GlobalNamespace::ColorType,
            pub _cutDirection_k__BackingField: crate::GlobalNamespace::NoteCutDirection,
            pub _timeToNextColorNote_k__BackingField: f32,
            pub _timeToPrevColorNote_k__BackingField: f32,
            pub _lineIndex_k__BackingField: i32,
            pub _noteLineLayer_k__BackingField: crate::GlobalNamespace::NoteLineLayer,
            pub _beforeJumpNoteLineLayer_k__BackingField: crate::GlobalNamespace::NoteLineLayer,
            pub _flipLineIndex_k__BackingField: i32,
            pub _flipYSide_k__BackingField: f32,
            pub _cutDirectionAngleOffset_k__BackingField: f32,
            pub _cutSfxVolumeMultiplier_k__BackingField: f32,
            pub _isArcHead_k__BackingField: bool,
            pub _isArcTail_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "NoteData+GameplayType")]
            pub GameplayType = crate::GlobalNamespace::NoteData_GameplayType;
            #[cfg(feature = "NoteData+ScoringType")]
            pub ScoringType = crate::GlobalNamespace::NoteData_ScoringType;
        }
        methods {
            inst fn ChangeNoteCutDirection(newCutDirection: crate::GlobalNamespace::NoteCutDirection);
            inst fn ChangeToBurstSliderHead();
            inst fn ChangeToGameNote();
            inst fn CopyWith(_cordl_time: crate::System::Nullable_1<f32>, beat: crate::System::Nullable_1<i32>, rotation: crate::System::Nullable_1<i32>, lineIndex: crate::System::Nullable_1<i32>, noteLineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>, beforeJumpNoteLineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>, gameplayType: crate::System::Nullable_1<crate::GlobalNamespace::NoteData_GameplayType>, scoringType: crate::System::Nullable_1<crate::GlobalNamespace::NoteData_ScoringType>, colorType: crate::System::Nullable_1<crate::GlobalNamespace::ColorType>, cutDirection: crate::System::Nullable_1<crate::GlobalNamespace::NoteCutDirection>, timeToNextColorNote: crate::System::Nullable_1<f32>, timeToPrevColorNote: crate::System::Nullable_1<f32>, flipLineIndex: crate::System::Nullable_1<i32>, flipYSide: crate::System::Nullable_1<f32>, cutDirectionAngleOffset: crate::System::Nullable_1<f32>, cutSfxVolumeMultiplier: crate::System::Nullable_1<f32>) -> __il::Gc<crate::GlobalNamespace::NoteData>;
            static fn CreateBasicNoteData(_cordl_time: f32, beat: f32, rotation: i32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer, colorType: crate::GlobalNamespace::ColorType, cutDirection: crate::GlobalNamespace::NoteCutDirection) -> __il::Gc<crate::GlobalNamespace::NoteData>;
            static fn CreateBombNoteData(_cordl_time: f32, beat: f32, rotation: i32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer) -> __il::Gc<crate::GlobalNamespace::NoteData>;
            static fn CreateBurstSliderNoteData(_cordl_time: f32, beat: f32, rotation: i32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer, beforeJumpNoteLineLayer: crate::GlobalNamespace::NoteLineLayer, colorType: crate::GlobalNamespace::ColorType, cutDirection: crate::GlobalNamespace::NoteCutDirection, cutSfxVolumeMultiplier: f32) -> __il::Gc<crate::GlobalNamespace::NoteData>;
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            inst fn GetCutDirectionAngleOffsetForSlider() -> f32;
            inst fn MarkAsSliderHead();
            inst fn MarkAsSliderTail();
            virtual(8) fn Mirror(lineCount: i32);
            ctor fn New(_cordl_time: f32, beat: f32, rotation: i32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer, beforeJumpNoteLineLayer: crate::GlobalNamespace::NoteLineLayer, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, scoringType: crate::GlobalNamespace::NoteData_ScoringType, colorType: crate::GlobalNamespace::ColorType, cutDirection: crate::GlobalNamespace::NoteCutDirection, timeToNextColorNote: f32, timeToPrevColorNote: f32, flipLineIndex: i32, flipYSide: f32, cutDirectionAngleOffset: f32, cutSfxVolumeMultiplier: f32);
            inst fn ResetNoteFlip();
            inst fn SetBeforeJumpNoteLineLayer(lineLayer: crate::GlobalNamespace::NoteLineLayer);
            inst fn SetCutDirectionAngleOffset(cutDirectionAngleOffset: f32);
            inst fn SetNoteFlipToNote(targetNote: __il::Gc<crate::GlobalNamespace::NoteData>);
            inst fn SetNoteToAnyCutDirection();
            static fn SubtypeIdentifier(colorType: crate::GlobalNamespace::ColorType) -> i32;
            inst fn TransformNoteAOrBToRandomType();
            inst fn _ctor(_cordl_time: f32, beat: f32, rotation: i32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer, beforeJumpNoteLineLayer: crate::GlobalNamespace::NoteLineLayer, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, scoringType: crate::GlobalNamespace::NoteData_ScoringType, colorType: crate::GlobalNamespace::ColorType, cutDirection: crate::GlobalNamespace::NoteCutDirection, timeToNextColorNote: f32, timeToPrevColorNote: f32, flipLineIndex: i32, flipYSide: f32, cutDirectionAngleOffset: f32, cutSfxVolumeMultiplier: f32) = ".ctor";
            inst fn get_beforeJumpNoteLineLayer() -> crate::GlobalNamespace::NoteLineLayer;
            inst fn get_colorType() -> crate::GlobalNamespace::ColorType;
            inst fn get_cutDirection() -> crate::GlobalNamespace::NoteCutDirection;
            inst fn get_cutDirectionAngleOffset() -> f32;
            inst fn get_cutSfxVolumeMultiplier() -> f32;
            inst fn get_flipLineIndex() -> i32;
            inst fn get_flipYSide() -> f32;
            inst fn get_gameplayType() -> crate::GlobalNamespace::NoteData_GameplayType;
            inst fn get_isArcHead() -> bool;
            inst fn get_isArcTail() -> bool;
            inst fn get_lineIndex() -> i32;
            inst fn get_noteLineLayer() -> crate::GlobalNamespace::NoteLineLayer;
            inst fn get_scoringType() -> crate::GlobalNamespace::NoteData_ScoringType;
            virtual(5) fn get_subtypeGroupIdentifier() -> i32;
            inst fn get_timeToNextColorNote() -> f32;
            inst fn get_timeToPrevColorNote() -> f32;
            inst fn set_beforeJumpNoteLineLayer(value: crate::GlobalNamespace::NoteLineLayer);
            inst fn set_colorType(value: crate::GlobalNamespace::ColorType);
            inst fn set_cutDirection(value: crate::GlobalNamespace::NoteCutDirection);
            inst fn set_cutDirectionAngleOffset(value: f32);
            inst fn set_cutSfxVolumeMultiplier(value: f32);
            inst fn set_flipLineIndex(value: i32);
            inst fn set_flipYSide(value: f32);
            inst fn set_gameplayType(value: crate::GlobalNamespace::NoteData_GameplayType);
            inst fn set_isArcHead(value: bool);
            inst fn set_isArcTail(value: bool);
            inst fn set_lineIndex(value: i32);
            inst fn set_noteLineLayer(value: crate::GlobalNamespace::NoteLineLayer);
            inst fn set_scoringType(value: crate::GlobalNamespace::NoteData_ScoringType);
            inst fn set_timeToNextColorNote(value: f32);
            inst fn set_timeToPrevColorNote(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_NoteData+GameplayType")]
cordl_type! {
    #[il2cpp("", "NoteData/GameplayType")]
    enum NoteData_GameplayType: i32 {
        Bomb = 1i32,
        BurstSliderElement = 3i32,
        BurstSliderHead = 2i32,
        Normal = 0i32,
    }
}
#[cfg(feature = "cordl_class_NoteData+ScoringType")]
cordl_type! {
    #[il2cpp("", "NoteData/ScoringType")]
    enum NoteData_ScoringType: i32 {
        ArcHead = 2i32,
        ArcHeadArcTail = 6i32,
        ArcTail = 3i32,
        ChainHead = 4i32,
        ChainHeadArcHead = 9i32,
        ChainHeadArcHeadArcTail = 10i32,
        ChainHeadArcTail = 7i32,
        ChainLink = 5i32,
        ChainLinkArcHead = 8i32,
        Ignore = -1i32,
        NoScore = 0i32,
        Normal = 1i32,
    }
}
