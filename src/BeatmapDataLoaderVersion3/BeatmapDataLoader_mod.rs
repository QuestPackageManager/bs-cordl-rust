use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader")]
    class BeatmapDataLoader: __il::Il2CppObject {
        consts {
            kDefaultNumberOfLines: i32 = 4i32;
        }
        types {
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+BasicEventConverter")]
            pub BasicEventConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BasicEventConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+BeatmapDataItemConverter")]
            pub BeatmapDataItemConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BeatmapDataItemConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+BombNoteConverter")]
            pub BombNoteConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BombNoteConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+BpmEventConverter")]
            pub BpmEventConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BpmEventConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+BurstSliderConverter")]
            pub BurstSliderConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BurstSliderConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+ColorBoostEventConverter")]
            pub ColorBoostEventConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_ColorBoostEventConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+ColorNoteConverter")]
            pub ColorNoteConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_ColorNoteConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+FloatVfxBaseDataConvertor")]
            pub FloatVfxBaseDataConvertor = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_FloatVfxBaseDataConvertor;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+FloatVfxEventBoxConverter")]
            pub FloatVfxEventBoxConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_FloatVfxEventBoxConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+IndexFilterConverter")]
            pub IndexFilterConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_IndexFilterConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+IntVfxBaseDataConvertor")]
            pub IntVfxBaseDataConvertor = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_IntVfxBaseDataConvertor;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+IntVfxEventBoxConverter")]
            pub IntVfxEventBoxConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_IntVfxEventBoxConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightColoBaseDataConvertor")]
            pub LightColoBaseDataConvertor = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_LightColoBaseDataConvertor;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightColorEventBoxConverter")]
            pub LightColorEventBoxConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_LightColorEventBoxConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightRotationBaseDataConvertor")]
            pub LightRotationBaseDataConvertor = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_LightRotationBaseDataConvertor;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightRotationEventBoxConverter")]
            pub LightRotationEventBoxConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_LightRotationEventBoxConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightTranslationBaseDataConvertor")]
            pub LightTranslationBaseDataConvertor = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_LightTranslationBaseDataConvertor;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightTranslationEventBoxConverter")]
            pub LightTranslationEventBoxConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_LightTranslationEventBoxConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+ObstacleConverter")]
            pub ObstacleConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_ObstacleConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+SliderConverter")]
            pub SliderConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_SliderConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+SpecialEventsFilter")]
            pub SpecialEventsFilter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_SpecialEventsFilter;
            #[cfg(feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+WaypointConverter")]
            pub WaypointConverter = crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_WaypointConverter;
        }
        methods {
            static fn ConvertBasicEvents(beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>, beatmapSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::BeatmapSaveData>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>, environmentKeywords: __il::Gc<crate::GlobalNamespace::EnvironmentKeywords>) -> bool;
            static fn ConvertEventBoxGroups(beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>, beatmapSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::BeatmapSaveData>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, environmentLightGroups: __il::Gc<crate::GlobalNamespace::IEnvironmentLightGroups>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) -> bool;
            static fn GetBeatmapDataBasicInfoFromSaveDataJson(beatmapJson: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapDataBasicInfo>;
            static fn GetBeatmapDataBasicInfoFromSaveDataJsonAsync(beatmapJson: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::BeatmapDataBasicInfo>>>;
            static fn GetBeatmapDataFromSaveData(beatmapSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::BeatmapSaveData>, defaultLightshowSaveData: __il::Gc<crate::BeatmapSaveDataVersion4::LightshowSaveData>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, startBpm: f32, loadingForDesignatedEnvironment: bool, environmentKeywords: __il::Gc<crate::GlobalNamespace::EnvironmentKeywords>, environmentLightGroups: __il::Gc<crate::GlobalNamespace::IEnvironmentLightGroups>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>, stopwatch: __il::Gc<crate::System::Diagnostics::Stopwatch>) -> __il::Gc<crate::GlobalNamespace::BeatmapData>;
            static fn GetBeatmapDataFromSaveDataJson(beatmapJson: __il::Gc<__il::Il2CppString>, defaultLightshowJson: __il::Gc<__il::Il2CppString>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, startBpm: f32, loadingForDesignatedEnvironment: bool, environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) -> __il::Gc<crate::GlobalNamespace::BeatmapData>;
            static fn GetBeatmapDataFromSaveDataJsonAsync(beatmapJson: __il::Gc<__il::Il2CppString>, defaultLightshowJson: __il::Gc<__il::Il2CppString>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, startBpm: f32, loadingForDesignatedEnvironment: bool, environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::BeatmapData>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+BasicEventConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/BasicEventConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+BasicEventConverter")]
    class BeatmapDataLoader_BasicEventConverter: crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BeatmapDataItemConverter {
        fields {
            pub _specialEventsFilter: __il::Gc<crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_SpecialEventsFilter>,
        }
        methods {
            inst fn Convert(basicEventSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::BasicEventData>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>, specialEventsFilter: __il::Gc<crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_SpecialEventsFilter>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>, specialEventsFilter: __il::Gc<crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_SpecialEventsFilter>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+BeatmapDataItemConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/BeatmapDataItemConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+BeatmapDataItemConverter")]
    class BeatmapDataLoader_BeatmapDataItemConverter: __il::Il2CppObject, contract = BeatmapDataLoader_BeatmapDataItemConverter_Methods {
        fields {
            pub _bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>,
            pub _rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>,
        }
        methods {
            inst fn BeatToRotation(beat: f32) -> i32;
            inst fn BeatToTime(beat: f32) -> f32;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+BombNoteConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/BombNoteConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+BombNoteConverter")]
    class BeatmapDataLoader_BombNoteConverter: crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BeatmapDataItemConverter {
        methods {
            inst fn Convert(bombNoteSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::BombNoteData>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+BpmEventConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/BpmEventConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+BpmEventConverter")]
    class BeatmapDataLoader_BpmEventConverter: crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BeatmapDataItemConverter {
        methods {
            inst fn Convert(bpmChangeEventSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::BpmChangeEventData>) -> __il::Gc<crate::GlobalNamespace::BPMChangeBeatmapEventData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+BurstSliderConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/BurstSliderConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+BurstSliderConverter")]
    class BeatmapDataLoader_BurstSliderConverter: crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BeatmapDataItemConverter {
        methods {
            inst fn Convert(sliderSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::BurstSliderData>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+ColorBoostEventConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/ColorBoostEventConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+ColorBoostEventConverter")]
    class BeatmapDataLoader_ColorBoostEventConverter: crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BeatmapDataItemConverter {
        methods {
            inst fn Convert(colorBoostEventSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::ColorBoostEventData>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+ColorNoteConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/ColorNoteConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+ColorNoteConverter")]
    class BeatmapDataLoader_ColorNoteConverter: crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BeatmapDataItemConverter {
        methods {
            inst fn Convert(colorNoteSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::ColorNoteData>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+FloatVfxBaseDataConvertor"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/FloatVfxBaseDataConvertor", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+FloatVfxBaseDataConvertor")]
    class BeatmapDataLoader_FloatVfxBaseDataConvertor: __il::Il2CppObject {
        methods {
            static fn Convert(vfxEventBaseData: i32, collection: __il::Gc<crate::BeatmapSaveDataVersion3::FxEventsCollection>) -> __il::Gc<crate::GlobalNamespace::FloatFxBaseData>;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+FloatVfxEventBoxConverter"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/FloatVfxEventBoxConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+FloatVfxEventBoxConverter")]
    class BeatmapDataLoader_FloatVfxEventBoxConverter: __il::Il2CppObject {
        fields {
            pub _fxEventsCollection: __il::Gc<crate::BeatmapSaveDataVersion3::FxEventsCollection>,
        }
        methods {
            inst fn Convert(saveData: __il::Gc<crate::BeatmapSaveDataVersion3::FxEventBox>, lightGroup: __il::Gc<crate::GlobalNamespace::ILightGroup>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>;
            ctor fn New(fxEventsCollection: __il::Gc<crate::BeatmapSaveDataVersion3::FxEventsCollection>);
            inst fn _ctor(fxEventsCollection: __il::Gc<crate::BeatmapSaveDataVersion3::FxEventsCollection>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+IndexFilterConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/IndexFilterConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+IndexFilterConverter")]
    class BeatmapDataLoader_IndexFilterConverter: __il::Il2CppObject {
        methods {
            static fn Convert(indexFilter: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>, groupSize: i32) -> __il::Gc<crate::GlobalNamespace::IndexFilter>;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+IntVfxBaseDataConvertor")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/IntVfxBaseDataConvertor", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+IntVfxBaseDataConvertor")]
    class BeatmapDataLoader_IntVfxBaseDataConvertor: __il::Il2CppObject {
        methods {
            static fn Convert(vfxEventBaseData: i32, collection: __il::Gc<crate::BeatmapSaveDataVersion3::FxEventsCollection>) -> __il::Gc<crate::GlobalNamespace::IntFxBaseData>;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+IntVfxEventBoxConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/IntVfxEventBoxConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+IntVfxEventBoxConverter")]
    class BeatmapDataLoader_IntVfxEventBoxConverter: __il::Il2CppObject {
        fields {
            pub _fxEventsCollection: __il::Gc<crate::BeatmapSaveDataVersion3::FxEventsCollection>,
        }
        methods {
            inst fn Convert(saveData: __il::Gc<crate::BeatmapSaveDataVersion3::FxEventBox>, lightGroup: __il::Gc<crate::GlobalNamespace::ILightGroup>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>;
            ctor fn New(fxEventsCollection: __il::Gc<crate::BeatmapSaveDataVersion3::FxEventsCollection>);
            inst fn _ctor(fxEventsCollection: __il::Gc<crate::BeatmapSaveDataVersion3::FxEventsCollection>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+LightColoBaseDataConvertor"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/LightColoBaseDataConvertor", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightColoBaseDataConvertor")]
    class BeatmapDataLoader_LightColoBaseDataConvertor: __il::Il2CppObject {
        methods {
            static fn Convert(saveData: __il::Gc<crate::BeatmapSaveDataVersion3::LightColorBaseData>) -> __il::Gc<crate::GlobalNamespace::LightColorBaseData>;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+LightColorEventBoxConverter"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/LightColorEventBoxConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightColorEventBoxConverter")]
    class BeatmapDataLoader_LightColorEventBoxConverter: __il::Il2CppObject {
        methods {
            static fn Convert(saveData: __il::Gc<crate::BeatmapSaveDataVersion3::LightColorEventBox>, lightGroupData: __il::Gc<crate::GlobalNamespace::ILightGroup>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+LightRotationBaseDataConvertor"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/LightRotationBaseDataConvertor", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightRotationBaseDataConvertor")]
    class BeatmapDataLoader_LightRotationBaseDataConvertor: __il::Il2CppObject {
        methods {
            static fn Convert(saveData: __il::Gc<crate::BeatmapSaveDataVersion3::LightRotationBaseData>) -> __il::Gc<crate::GlobalNamespace::LightRotationBaseData>;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+LightRotationEventBoxConverter"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/LightRotationEventBoxConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightRotationEventBoxConverter")]
    class BeatmapDataLoader_LightRotationEventBoxConverter: __il::Il2CppObject {
        methods {
            static fn Convert(saveData: __il::Gc<crate::BeatmapSaveDataVersion3::LightRotationEventBox>, lightGroupData: __il::Gc<crate::GlobalNamespace::ILightGroup>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+LightTranslationBaseDataConvertor"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/LightTranslationBaseDataConvertor", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightTranslationBaseDataConvertor")]
    class BeatmapDataLoader_LightTranslationBaseDataConvertor: __il::Il2CppObject {
        methods {
            static fn Convert(saveData: __il::Gc<crate::BeatmapSaveDataVersion3::LightTranslationBaseData>) -> __il::Gc<crate::GlobalNamespace::LightTranslationBaseData>;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+LightTranslationEventBoxConverter"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/LightTranslationEventBoxConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+LightTranslationEventBoxConverter")]
    class BeatmapDataLoader_LightTranslationEventBoxConverter: __il::Il2CppObject {
        methods {
            static fn Convert(saveData: __il::Gc<crate::BeatmapSaveDataVersion3::LightTranslationEventBox>, lightGroupData: __il::Gc<crate::GlobalNamespace::ILightGroup>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+ObstacleConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/ObstacleConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+ObstacleConverter")]
    class BeatmapDataLoader_ObstacleConverter: crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BeatmapDataItemConverter {
        methods {
            inst fn Convert(obstacleSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::ObstacleData>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            static fn GetNoteLineLayer(lineLayer: i32) -> crate::GlobalNamespace::NoteLineLayer;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+SliderConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/SliderConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+SliderConverter")]
    class BeatmapDataLoader_SliderConverter: crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BeatmapDataItemConverter {
        methods {
            inst fn Convert(sliderSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::SliderData>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+SpecialEventsFilter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/SpecialEventsFilter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+SpecialEventsFilter")]
    class BeatmapDataLoader_SpecialEventsFilter: __il::Il2CppObject {
        fields {
            pub _eventTypesToFilter: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>,
        }
        methods {
            inst fn IsEventValid(basicBeatmapEventType: crate::BeatmapSaveDataCommon::BeatmapEventType) -> bool;
            ctor fn New(basicEventTypesWithKeywords: __il::Gc<crate::BeatmapSaveDataCommon::BasicEventTypesWithKeywords>, environmentKeywords: __il::Gc<crate::GlobalNamespace::EnvironmentKeywords>);
            inst fn _ctor(basicEventTypesWithKeywords: __il::Gc<crate::BeatmapSaveDataCommon::BasicEventTypesWithKeywords>, environmentKeywords: __il::Gc<crate::GlobalNamespace::EnvironmentKeywords>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion3+BeatmapDataLoader+WaypointConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion3", "BeatmapDataLoader/WaypointConverter", feature = "BeatmapDataLoaderVersion3+BeatmapDataLoader+WaypointConverter")]
    class BeatmapDataLoader_WaypointConverter: crate::BeatmapDataLoaderVersion3::BeatmapDataLoader_BeatmapDataItemConverter {
        methods {
            inst fn Convert(waypointSaveData: __il::Gc<crate::BeatmapSaveDataVersion3::WaypointData>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
