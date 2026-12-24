use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderController")]
cordl_type! {
    #[il2cpp("", "SliderController", feature = "SliderController")]
    class SliderController: crate::GlobalNamespace::SliderControllerBase, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IBeatmapObjectController,
        }
        fields {
            pub _sliderIntensityEffect: __il::Gc<crate::GlobalNamespace::SliderIntensityEffect>,
            pub _sliderMeshController: __il::Gc<crate::GlobalNamespace::SliderMeshController>,
            pub _sliderMovement: __il::Gc<crate::GlobalNamespace::SliderMovement>,
            pub _closeInteractionSaberPosSmoothParam: f32,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub _jumpOffsetYProvider: __il::Gc<crate::GlobalNamespace::IJumpOffsetYProvider>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _sliderDidFinishMovement: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISliderDidFinishJumpEvent>>>,
            pub _sliderDidStartDissolving: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISliderDidStartDissolvingEvent>>>,
            pub _sliderDidDissolve: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISliderDidDissolveEvent>>>,
            pub _sliderHeadDidMovePastCutMark: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISliderHeadDidMovePastCutMarkEvent>>>,
            pub _sliderTailDidMovePastCutMark: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISliderTailDidMovePastCutMarkEvent>>>,
            pub _lengthType: crate::GlobalNamespace::SliderController_LengthType,
            pub _sliderData: __il::Gc<crate::GlobalNamespace::SliderData>,
            pub _sliderSpawnData: crate::GlobalNamespace::SliderSpawnData,
            pub _saber: __il::Gc<crate::GlobalNamespace::Saber>,
            pub _sliderDuration: f32,
            pub _initColor: crate::UnityEngine::Color,
            pub _attractingSaber: bool,
            pub _randomValue: f32,
            pub _zDistanceBetweenNotes: f32,
            pub _jumpOffsetY: f32,
            pub _closeSmoothedSaberInteractionPos: __il::Gc<crate::GlobalNamespace::FixedUpdateVector3SmoothValue>,
        }
        consts {
            kSaberAttractPointNormalizedPosition: f32 = 0.7f32;
        }
        types {
            #[cfg(feature = "SliderController+LengthType")]
            pub LengthType = crate::GlobalNamespace::SliderController_LengthType;
            #[cfg(feature = "SliderController+Pool")]
            pub Pool = crate::GlobalNamespace::SliderController_Pool;
        }
        methods {
            inst fn Awake();
            inst fn Dissolve(duration: f32);
            inst fn DissolveCoroutine(duration: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn FixedUpdate();
            static fn GetSaberInteractionPoint(saber: __il::Gc<crate::GlobalNamespace::Saber>) -> crate::UnityEngine::Vector3;
            inst fn HandleFadeInDidStart();
            inst fn HandleHeadDidMovePastCutMark();
            inst fn HandleMovementDidFinish();
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn HandleNoteWasMissed(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandleTailDidMovePastCutMark();
            inst fn Hide(hide: bool);
            inst fn Init(lengthType: crate::GlobalNamespace::SliderController_LengthType, sliderData: __il::Gc<crate::GlobalNamespace::SliderData>, sliderSpawnData: __il::ByRef<crate::GlobalNamespace::SliderSpawnData>, noteUniformScale: f32, randomValue: f32);
            inst fn IsNoteStartOfThisSlider(noteData: __il::Gc<crate::GlobalNamespace::NoteData>) -> bool;
            inst fn ManualUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Pause(pause: bool);
            inst fn SetSaberAttraction(saberAttraction: bool);
            inst fn Start();
            inst fn Update();
            inst fn UpdateMaterialPropertyBlock(timeSinceHeadNoteJump: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_closeSmoothedSaberInteractionPos() -> __il::Gc<crate::GlobalNamespace::FixedUpdateVector3SmoothValue>;
            inst fn get_initColor() -> crate::UnityEngine::Color;
            inst fn get_jumpOffsetY() -> f32;
            inst fn get_lengthType() -> crate::GlobalNamespace::SliderController_LengthType;
            inst fn get_randomValue() -> f32;
            inst fn get_saberInteractionParam() -> f32;
            inst fn get_sliderData() -> __il::Gc<crate::GlobalNamespace::SliderData>;
            inst fn get_sliderDidDissolveEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISliderDidDissolveEvent>>>;
            inst fn get_sliderDidFinishJumpEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISliderDidFinishJumpEvent>>>;
            inst fn get_sliderDidStartDissolvingEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISliderDidStartDissolvingEvent>>>;
            inst fn get_sliderDuration() -> f32;
            inst fn get_sliderHeadDidMovePastCutMark() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISliderHeadDidMovePastCutMarkEvent>>>;
            inst fn get_sliderIntensityEffect() -> __il::Gc<crate::GlobalNamespace::SliderIntensityEffect>;
            inst fn get_sliderMeshController() -> __il::Gc<crate::GlobalNamespace::SliderMeshController>;
            inst fn get_sliderMovement() -> __il::Gc<crate::GlobalNamespace::SliderMovement>;
            inst fn get_sliderSpawnData() -> crate::GlobalNamespace::SliderSpawnData;
            inst fn get_sliderTailDidMovePastCutMark() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISliderTailDidMovePastCutMarkEvent>>>;
            inst fn get_zDistanceBetweenNotes() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_SliderController+LengthType")]
cordl_type! {
    #[il2cpp("", "SliderController/LengthType")]
    enum SliderController_LengthType: i32 {
        Long = 2i32,
        Medium = 1i32,
        Short = 0i32,
    }
}
#[cfg(feature = "cordl_class_SliderController+Pool")]
cordl_type! {
    #[il2cpp("", "SliderController/Pool", feature = "SliderController+Pool")]
    class SliderController_Pool: __il::Il2CppObject {
        fields {
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>,
            pub _shortPool: __il::Gc<crate::GlobalNamespace::SliderController_Pool_Short>,
            pub _mediumPool: __il::Gc<crate::GlobalNamespace::SliderController_Pool_Medium>,
            pub _longPool: __il::Gc<crate::GlobalNamespace::SliderController_Pool_Long>,
        }
        consts {
            kMinDistanceToUseLong: f32 = 15f32;
            kMinDistanceToUseMedium: f32 = 5f32;
        }
        types {
            #[cfg(feature = "SliderController+Pool+Long")]
            pub Long = crate::GlobalNamespace::SliderController_Pool_Long;
            #[cfg(feature = "SliderController+Pool+Medium")]
            pub Medium = crate::GlobalNamespace::SliderController_Pool_Medium;
            #[cfg(feature = "SliderController+Pool+Short")]
            pub Short = crate::GlobalNamespace::SliderController_Pool_Short;
        }
        methods {
            inst fn GetLengthFromSliderData(sliderNoteData: __il::Gc<crate::GlobalNamespace::SliderData>, sliderSpawnData: crate::GlobalNamespace::SliderSpawnData) -> crate::GlobalNamespace::SliderController_LengthType;
            inst fn GetPool(lengthType: crate::GlobalNamespace::SliderController_LengthType) -> __il::Gc<crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::SliderController>>>;
            ctor fn New(variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>, shortPool: __il::Gc<crate::GlobalNamespace::SliderController_Pool_Short>, mediumPool: __il::Gc<crate::GlobalNamespace::SliderController_Pool_Medium>, longPool: __il::Gc<crate::GlobalNamespace::SliderController_Pool_Long>);
            inst fn _ctor(variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>, shortPool: __il::Gc<crate::GlobalNamespace::SliderController_Pool_Short>, mediumPool: __il::Gc<crate::GlobalNamespace::SliderController_Pool_Medium>, longPool: __il::Gc<crate::GlobalNamespace::SliderController_Pool_Long>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SliderController+Pool+Long")]
cordl_type! {
    #[il2cpp("", "SliderController/Pool/Long", feature = "SliderController+Pool+Long")]
    class SliderController_Pool_Long: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::SliderController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SliderController+Pool+Medium")]
cordl_type! {
    #[il2cpp("", "SliderController/Pool/Medium", feature = "SliderController+Pool+Medium")]
    class SliderController_Pool_Medium: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::SliderController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SliderController+Pool+Short")]
cordl_type! {
    #[il2cpp("", "SliderController/Pool/Short", feature = "SliderController+Pool+Short")]
    class SliderController_Pool_Short: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::SliderController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
