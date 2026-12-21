use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion2_6_0AndEarlier", "BeatmapDataLoader", feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader")]
    class BeatmapDataLoader: __il::Il2CppObject {
        consts {
            kDefaultNumberOfLines: i32 = 4i32;
        }
        types {
            #[cfg(feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+BasicEventConverter")]
            pub BasicEventConverter = crate::BeatmapDataLoaderVersion2_6_0AndEarlier::BeatmapDataLoader_BasicEventConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+ColorNoteConverter")]
            pub ColorNoteConverter = crate::BeatmapDataLoaderVersion2_6_0AndEarlier::BeatmapDataLoader_ColorNoteConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+ObstacleConverter")]
            pub ObstacleConverter = crate::BeatmapDataLoaderVersion2_6_0AndEarlier::BeatmapDataLoader_ObstacleConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+SliderConverter")]
            pub SliderConverter = crate::BeatmapDataLoaderVersion2_6_0AndEarlier::BeatmapDataLoader_SliderConverter;
            #[cfg(feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+SpecialEventsFilter")]
            pub SpecialEventsFilter = crate::BeatmapDataLoaderVersion2_6_0AndEarlier::BeatmapDataLoader_SpecialEventsFilter;
            #[cfg(feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+WaypointConverter")]
            pub WaypointConverter = crate::BeatmapDataLoaderVersion2_6_0AndEarlier::BeatmapDataLoader_WaypointConverter;
        }
        methods {
            static fn BeatmapSaveDataAreSorted(beatmapSaveData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::BeatmapSaveDataItem>>>) -> bool;
            static fn ConvertBeatmapSaveDataPreV2_5_0Inline(beatmapSaveData: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::BeatmapSaveData>);
            static fn GetBeatmapDataBasicInfoFromSaveDataJson(beatmapSaveDataJson: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapDataBasicInfo>;
            static fn GetBeatmapDataBasicInfoFromSaveDataJsonAsync(beatmapJson: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::BeatmapDataBasicInfo>>>;
            static fn GetBeatmapDataFromSaveData(beatmapSaveData: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::BeatmapSaveData>, defaultLightshowSaveData: __il::Gc<crate::BeatmapSaveDataVersion4::LightshowSaveData>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, startBpm: f32, loadingForDesignatedEnvironment: bool, environmentKeywords: __il::Gc<crate::GlobalNamespace::EnvironmentKeywords>, environmentLightGroups: __il::Gc<crate::GlobalNamespace::IEnvironmentLightGroups>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) -> __il::Gc<crate::GlobalNamespace::BeatmapData>;
            static fn GetBeatmapDataFromSaveDataJson(beatmapJson: __il::Gc<__il::Il2CppString>, defaultLightshowSaveDataJson: __il::Gc<__il::Il2CppString>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, startBpm: f32, loadingForDesignatedEnvironment: bool, environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) -> __il::Gc<crate::GlobalNamespace::BeatmapData>;
            static fn GetBeatmapDataFromSaveDataJsonAsync(beatmapJson: __il::Gc<__il::Il2CppString>, defaultLightshowSaveDataJson: __il::Gc<__il::Il2CppString>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, startBpm: f32, loadingForDesignatedEnvironment: bool, environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::BeatmapData>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+BasicEventConverter"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion2_6_0AndEarlier", "BeatmapDataLoader/BasicEventConverter", feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+BasicEventConverter")]
    class BeatmapDataLoader_BasicEventConverter: crate::GlobalNamespace::BeatToTimeConverter {
        fields {
            pub _specialEventsFilter: __il::Gc<crate::BeatmapDataLoaderVersion2_6_0AndEarlier::BeatmapDataLoader_SpecialEventsFilter>,
            pub _canUseEnvironmentEventsAndShouldLoadDynamicEvents: bool,
        }
        methods {
            inst fn Convert(e: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::EventData>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, specialEventsFilter: __il::Gc<crate::BeatmapDataLoaderVersion2_6_0AndEarlier::BeatmapDataLoader_SpecialEventsFilter>, canUseEnvironmentEventsAndShouldLoadDynamicEvents: bool);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, specialEventsFilter: __il::Gc<crate::BeatmapDataLoaderVersion2_6_0AndEarlier::BeatmapDataLoader_SpecialEventsFilter>, canUseEnvironmentEventsAndShouldLoadDynamicEvents: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+ColorNoteConverter"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion2_6_0AndEarlier", "BeatmapDataLoader/ColorNoteConverter", feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+ColorNoteConverter")]
    class BeatmapDataLoader_ColorNoteConverter: crate::GlobalNamespace::BeatToTimeAndRotationConverter {
        methods {
            inst fn Convert(n: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::NoteData>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+ObstacleConverter"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion2_6_0AndEarlier", "BeatmapDataLoader/ObstacleConverter", feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+ObstacleConverter")]
    class BeatmapDataLoader_ObstacleConverter: crate::GlobalNamespace::BeatToTimeAndRotationConverter {
        methods {
            inst fn Convert(o: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::ObstacleData>) -> __il::Gc<crate::GlobalNamespace::ObstacleData>;
            static fn GetHeightForObstacleType(obstacleType: crate::BeatmapSaveDataVersion2_6_0AndEarlier::ObstacleType) -> i32;
            static fn GetLayerForObstacleType(obstacleType: crate::BeatmapSaveDataVersion2_6_0AndEarlier::ObstacleType) -> i32;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+SliderConverter"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion2_6_0AndEarlier", "BeatmapDataLoader/SliderConverter", feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+SliderConverter")]
    class BeatmapDataLoader_SliderConverter: crate::GlobalNamespace::BeatToTimeAndRotationConverter {
        methods {
            inst fn Convert(s: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SliderData>) -> __il::Gc<crate::GlobalNamespace::SliderData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+SpecialEventsFilter"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion2_6_0AndEarlier", "BeatmapDataLoader/SpecialEventsFilter", feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+SpecialEventsFilter")]
    class BeatmapDataLoader_SpecialEventsFilter: __il::Il2CppObject {
        fields {
            pub _eventTypesToFilter: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>,
        }
        methods {
            inst fn IsEventValid(basicBeatmapEventType: crate::BeatmapSaveDataCommon::BeatmapEventType) -> bool;
            ctor fn New(basicEventTypesWithKeywords: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SpecialEventKeywordFiltersData>, environmentKeywords: __il::Gc<crate::GlobalNamespace::EnvironmentKeywords>);
            inst fn _ctor(basicEventTypesWithKeywords: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SpecialEventKeywordFiltersData>, environmentKeywords: __il::Gc<crate::GlobalNamespace::EnvironmentKeywords>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+WaypointConverter"
)]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion2_6_0AndEarlier", "BeatmapDataLoader/WaypointConverter", feature = "BeatmapDataLoaderVersion2_6_0AndEarlier+BeatmapDataLoader+WaypointConverter")]
    class BeatmapDataLoader_WaypointConverter: crate::GlobalNamespace::BeatToTimeAndRotationConverter {
        methods {
            inst fn Convert(waypointSaveData: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::WaypointData>) -> __il::Gc<crate::GlobalNamespace::WaypointData>;
            ctor fn New(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>);
            inst fn _ctor(bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, rotationTimeProcessor: __il::Gc<crate::GlobalNamespace::RotationTimeProcessor>) = ".ctor";
        }
    }
}
