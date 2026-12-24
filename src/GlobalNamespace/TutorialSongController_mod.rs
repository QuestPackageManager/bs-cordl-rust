use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialSongController")]
cordl_type! {
    #[il2cpp("", "TutorialSongController", feature = "TutorialSongController")]
    class TutorialSongController: crate::GlobalNamespace::SongController, marker = UnityObject {
        fields {
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _startWaitTimeInBeats: i32,
            pub _numberOfBeatsToSnap: i32,
            pub _obstacleDurationInBeats: i32,
            pub _noteCuttingTutorialPartDidStartSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _noteCuttingInAnyDirectionDidStartSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _chainCuttingDidStartSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _arcCuttingDidStartSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _arcMiddleInfoSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _chainLinkMissedSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _arcHeadOrTailMissedSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _bombCuttingTutorialPartDidStartSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _leftObstacleTutorialPartDidStartSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _rightObstacleTutorialPartDidStartSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _topObstacleTutorialPartDidStartSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _noteWasCutOKSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _noteWasCutTooSoonSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _noteWasCutWithWrongColorSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _noteWasCutFromDifferentDirectionSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _noteWasCutWithSlowSpeedSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _bombWasCutSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _initData: __il::Gc<crate::GlobalNamespace::TutorialSongController_InitData>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _tutorialBeatmapObjectIndex: i32,
            pub _prevSpawnedBeatmapObjectIndex: i32,
            pub _songBpm: f32,
            pub _beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>,
            pub _currentSequenceCutInfo: __il::Gc<crate::GlobalNamespace::TutorialSongController_SequenceCutInfo>,
            pub _normalModeTutorialObjectsSpawnData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TutorialSongController_TutorialObjectSpawnData>>>,
        }
        types {
            #[cfg(feature = "TutorialSongController+InitData")]
            pub InitData = crate::GlobalNamespace::TutorialSongController_InitData;
            #[cfg(feature = "TutorialSongController+SequenceCutInfo")]
            pub SequenceCutInfo = crate::GlobalNamespace::TutorialSongController_SequenceCutInfo;
            #[cfg(feature = "TutorialSongController+TutorialArcSpawnData")]
            pub TutorialArcSpawnData = crate::GlobalNamespace::TutorialSongController_TutorialArcSpawnData;
            #[cfg(feature = "TutorialSongController+TutorialBasicNoteSpawnData")]
            pub TutorialBasicNoteSpawnData = crate::GlobalNamespace::TutorialSongController_TutorialBasicNoteSpawnData;
            #[cfg(feature = "TutorialSongController+TutorialBombNoteSpawnData")]
            pub TutorialBombNoteSpawnData = crate::GlobalNamespace::TutorialSongController_TutorialBombNoteSpawnData;
            #[cfg(feature = "TutorialSongController+TutorialChainSpawnData")]
            pub TutorialChainSpawnData = crate::GlobalNamespace::TutorialSongController_TutorialChainSpawnData;
            #[cfg(feature = "TutorialSongController+TutorialJumpingNoteSpawnData")]
            pub TutorialJumpingNoteSpawnData = crate::GlobalNamespace::TutorialSongController_TutorialJumpingNoteSpawnData;
            #[cfg(feature = "TutorialSongController+TutorialObjectSpawnData")]
            pub TutorialObjectSpawnData = crate::GlobalNamespace::TutorialSongController_TutorialObjectSpawnData;
            #[cfg(feature = "TutorialSongController+TutorialObstacleSpawnData")]
            pub TutorialObstacleSpawnData = crate::GlobalNamespace::TutorialSongController_TutorialObstacleSpawnData;
        }
        methods {
            inst fn Awake();
            inst fn CreateArcData(headData: __il::Gc<crate::GlobalNamespace::NoteData>, tailData: __il::Gc<crate::GlobalNamespace::NoteData>) -> __il::Gc<crate::GlobalNamespace::SliderData>;
            inst fn CreateBasicNoteData(_cordl_time: f32, beat: i32, tutorialBasicNoteSpawnData: __il::Gc<crate::GlobalNamespace::TutorialSongController_TutorialBasicNoteSpawnData>) -> __il::Gc<crate::GlobalNamespace::NoteData>;
            inst fn CreateBombNoteData(_cordl_time: f32, beat: i32, tutorialBombNoteSpawnData: __il::Gc<crate::GlobalNamespace::TutorialSongController_TutorialBombNoteSpawnData>) -> __il::Gc<crate::GlobalNamespace::NoteData>;
            inst fn CreateChainData(_cordl_time: f32, tailTime: f32, beat: i32, tutorialChainSpawnData: __il::Gc<crate::GlobalNamespace::TutorialSongController_TutorialChainSpawnData>) -> crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::NoteData>, __il::Gc<crate::GlobalNamespace::SliderData>>;
            inst fn CreateObstacleData(_cordl_time: f32, beat: i32, tutorialObstacleSpawnData: __il::Gc<crate::GlobalNamespace::TutorialSongController_TutorialObstacleSpawnData>) -> __il::Gc<crate::GlobalNamespace::ObstacleData>;
            inst fn GetNextBeatmapObjectBeat(beatOffset: i32) -> i32;
            inst fn GetTimeFromBeat(beatNumber: i32) -> f32;
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn HandleNoteWasMissed(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandleObstacleDidPassThreeQuartersOfMove2(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            ctor fn New();
            inst fn OnDestroy();
            virtual(5) fn PauseSong();
            inst fn RaiseSignalForIncorrectCutSequence();
            inst fn RaiseSignalsForIndividualCut(noteCutInfo: crate::GlobalNamespace::NoteCutInfo);
            virtual(6) fn ResumeSong();
            inst fn Start();
            inst fn StartSong(startTimeOffset: f32);
            virtual(4) fn StopSong();
            inst fn UpdateBeatmapData(noteTime: f32, noteBeat: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TutorialSongController+InitData")]
cordl_type! {
    #[il2cpp("", "TutorialSongController/InitData", feature = "TutorialSongController+InitData")]
    class TutorialSongController_InitData: __il::Il2CppObject {
        fields {
            pub songBpm: f32,
            pub beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>,
        }
        methods {
            ctor fn New(songBpm: f32, beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>);
            inst fn _ctor(songBpm: f32, beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TutorialSongController+SequenceCutInfo")]
cordl_type! {
    #[il2cpp("", "TutorialSongController/SequenceCutInfo", feature = "TutorialSongController+SequenceCutInfo")]
    class TutorialSongController_SequenceCutInfo: __il::Il2CppObject {
        fields {
            pub anyWasCutTooSoon: bool,
            pub allSaberTypeOK: bool,
            pub allSpeedOK: bool,
            pub allDirectionOK: bool,
            pub noteType: crate::GlobalNamespace::TutorialSongController_SequenceCutInfo_NoteType,
            pub cuttableObjectsCount: i32,
            pub cutObjects: i32,
            pub missedObjects: i32,
        }
        types {
            #[cfg(feature = "TutorialSongController+SequenceCutInfo+NoteType")]
            pub NoteType = crate::GlobalNamespace::TutorialSongController_SequenceCutInfo_NoteType;
        }
        methods {
            inst fn MarkCut(noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn MarkMiss();
            ctor fn New(cuttableObjectsCount: i32, noteType: crate::GlobalNamespace::TutorialSongController_SequenceCutInfo_NoteType);
            inst fn _ctor(cuttableObjectsCount: i32, noteType: crate::GlobalNamespace::TutorialSongController_SequenceCutInfo_NoteType) = ".ctor";
            inst fn get_allIsOK() -> bool;
            inst fn get_isFinished() -> bool;
            inst fn get_missedAny() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_TutorialSongController+SequenceCutInfo+NoteType")]
cordl_type! {
    #[il2cpp("", "TutorialSongController/SequenceCutInfo/NoteType")]
    enum TutorialSongController_SequenceCutInfo_NoteType: i32 {
        Arc = 2i32,
        Chain = 1i32,
        Normal = 0i32,
    }
}
#[cfg(feature = "cordl_class_TutorialSongController+TutorialArcSpawnData")]
cordl_type! {
    #[il2cpp("", "TutorialSongController/TutorialArcSpawnData", feature = "TutorialSongController+TutorialArcSpawnData")]
    class TutorialSongController_TutorialArcSpawnData: crate::GlobalNamespace::TutorialSongController_TutorialObjectSpawnData {
        fields {
            pub headNote: __il::Gc<crate::GlobalNamespace::TutorialSongController_TutorialBasicNoteSpawnData>,
            pub tailNote: __il::Gc<crate::GlobalNamespace::TutorialSongController_TutorialBasicNoteSpawnData>,
        }
        methods {
            ctor fn New(signal: __il::Gc<crate::GlobalNamespace::Signal>, headNote: __il::Gc<crate::GlobalNamespace::TutorialSongController_TutorialBasicNoteSpawnData>, tailNote: __il::Gc<crate::GlobalNamespace::TutorialSongController_TutorialBasicNoteSpawnData>);
            inst fn _ctor(signal: __il::Gc<crate::GlobalNamespace::Signal>, headNote: __il::Gc<crate::GlobalNamespace::TutorialSongController_TutorialBasicNoteSpawnData>, tailNote: __il::Gc<crate::GlobalNamespace::TutorialSongController_TutorialBasicNoteSpawnData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TutorialSongController+TutorialBasicNoteSpawnData")]
cordl_type! {
    #[il2cpp("", "TutorialSongController/TutorialBasicNoteSpawnData", feature = "TutorialSongController+TutorialBasicNoteSpawnData")]
    class TutorialSongController_TutorialBasicNoteSpawnData: crate::GlobalNamespace::TutorialSongController_TutorialJumpingNoteSpawnData {
        fields {
            pub cutDirection: crate::GlobalNamespace::NoteCutDirection,
            pub colorType: crate::GlobalNamespace::ColorType,
        }
        methods {
            ctor fn New(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer, cutDirection: crate::GlobalNamespace::NoteCutDirection, colorType: crate::GlobalNamespace::ColorType);
            inst fn _ctor(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer, cutDirection: crate::GlobalNamespace::NoteCutDirection, colorType: crate::GlobalNamespace::ColorType) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TutorialSongController+TutorialBombNoteSpawnData")]
cordl_type! {
    #[il2cpp("", "TutorialSongController/TutorialBombNoteSpawnData", feature = "TutorialSongController+TutorialBombNoteSpawnData")]
    class TutorialSongController_TutorialBombNoteSpawnData: crate::GlobalNamespace::TutorialSongController_TutorialJumpingNoteSpawnData {
        methods {
            ctor fn New(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer);
            inst fn _ctor(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TutorialSongController+TutorialChainSpawnData")]
cordl_type! {
    #[il2cpp("", "TutorialSongController/TutorialChainSpawnData", feature = "TutorialSongController+TutorialChainSpawnData")]
    class TutorialSongController_TutorialChainSpawnData: crate::GlobalNamespace::TutorialSongController_TutorialObjectSpawnData, fields_at = 0x24 {
        fields {
            pub colorType: crate::GlobalNamespace::ColorType,
            pub headLineLayer: crate::GlobalNamespace::NoteLineLayer,
            pub headCutDirection: crate::GlobalNamespace::NoteCutDirection,
            pub tailLineIndex: i32,
            pub tailLineLayer: crate::GlobalNamespace::NoteLineLayer,
            pub sliceCount: i32,
            pub squishAmount: f32,
            pub tailTimeOffset: f32,
        }
        methods {
            ctor fn New(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32, colorType: crate::GlobalNamespace::ColorType, headLineLayer: crate::GlobalNamespace::NoteLineLayer, headCutDirection: crate::GlobalNamespace::NoteCutDirection, tailLineIndex: i32, tailLineLayer: crate::GlobalNamespace::NoteLineLayer, sliceCount: i32, squishAmount: f32, tailTimeOffset: f32);
            inst fn _ctor(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32, colorType: crate::GlobalNamespace::ColorType, headLineLayer: crate::GlobalNamespace::NoteLineLayer, headCutDirection: crate::GlobalNamespace::NoteCutDirection, tailLineIndex: i32, tailLineLayer: crate::GlobalNamespace::NoteLineLayer, sliceCount: i32, squishAmount: f32, tailTimeOffset: f32) = ".ctor";
            inst fn get_headLineIndex() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_TutorialSongController+TutorialJumpingNoteSpawnData")]
cordl_type! {
    #[il2cpp("", "TutorialSongController/TutorialJumpingNoteSpawnData", feature = "TutorialSongController+TutorialJumpingNoteSpawnData")]
    class TutorialSongController_TutorialJumpingNoteSpawnData: crate::GlobalNamespace::TutorialSongController_TutorialObjectSpawnData, fields_at = 0x24, contract = TutorialSongController_TutorialJumpingNoteSpawnData_Methods {
        fields {
            pub noteLineLayer: crate::GlobalNamespace::NoteLineLayer,
        }
        methods {
            ctor fn New(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer);
            inst fn _ctor(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TutorialSongController+TutorialObjectSpawnData")]
cordl_type! {
    #[il2cpp("", "TutorialSongController/TutorialObjectSpawnData", feature = "TutorialSongController+TutorialObjectSpawnData")]
    class TutorialSongController_TutorialObjectSpawnData: __il::Il2CppObject, contract = TutorialSongController_TutorialObjectSpawnData_Methods {
        fields {
            pub signal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub beatOffset: i32,
            pub firstTimeBeatOffset: i32,
            pub lineIndex: i32,
        }
        methods {
            ctor fn New(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32);
            inst fn _ctor(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TutorialSongController+TutorialObstacleSpawnData")]
cordl_type! {
    #[il2cpp("", "TutorialSongController/TutorialObstacleSpawnData", feature = "TutorialSongController+TutorialObstacleSpawnData")]
    class TutorialSongController_TutorialObstacleSpawnData: crate::GlobalNamespace::TutorialSongController_TutorialObjectSpawnData, fields_at = 0x24 {
        fields {
            pub noteLineLayer: crate::GlobalNamespace::NoteLineLayer,
            pub width: i32,
            pub height: i32,
        }
        methods {
            ctor fn New(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32, width: i32, height: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer);
            inst fn _ctor(signal: __il::Gc<crate::GlobalNamespace::Signal>, firstTimeBeatOffset: i32, beatOffset: i32, lineIndex: i32, width: i32, height: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer) = ".ctor";
        }
    }
}
