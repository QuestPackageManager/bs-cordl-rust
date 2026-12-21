use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+TrackDefinitions+DataModels+EnvironmentTrackDefinitionModel"
)]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions.DataModels", "EnvironmentTrackDefinitionModel", feature = "BeatSaber+TrackDefinitions+DataModels+EnvironmentTrackDefinitionModel")]
    class EnvironmentTrackDefinitionModel: __il::Il2CppObject {
        fields {
            pub _trackDefinition: __il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO>,
            pub _beatmapTypeToTrackInfoMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::BasicBeatmapEventType, __il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo>>>,
            pub _trackDefinitionToTrackInfoListMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::BeatSaber::TrackDefinitions::EventTrackDefinitionSO>, __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo>>>>>,
            pub _trackPageToTrackInfoListMap: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo>>>>>,
            pub _trackPageToTrackToolbarTypeMap: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<crate::BeatSaber::TrackDefinitions::DataModels::TrackToolbarType>>>>,
            pub _visibleTrackInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo>>>,
            pub _groupIdToPageMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub _groupIdToTrackMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_EventBoxGroupTrackInfo>>>,
            pub _spawnableEventBoxGroupTracksByPageMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::TrackDefinitions::DataModels::EnvironmentTrackDefinitionModel_SpawnableEventBoxGroupTrack>>>>>,
        }
        types {
            #[cfg(feature = "BeatSaber+TrackDefinitions+DataModels+EnvironmentTrackDefinitionModel+SpawnableEventBoxGroupTrack")]
            pub SpawnableEventBoxGroupTrack = crate::BeatSaber::TrackDefinitions::DataModels::EnvironmentTrackDefinitionModel_SpawnableEventBoxGroupTrack;
            #[cfg(feature = "BeatSaber+TrackDefinitions+DataModels+EnvironmentTrackDefinitionModel+SpawnableEventBoxGroupTypeTrack")]
            pub SpawnableEventBoxGroupTypeTrack = crate::BeatSaber::TrackDefinitions::DataModels::EnvironmentTrackDefinitionModel_SpawnableEventBoxGroupTypeTrack;
        }
        methods {
            inst fn GetSpawnableEventBoxGroupTracks(pageId: i32) -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::TrackDefinitions::DataModels::EnvironmentTrackDefinitionModel_SpawnableEventBoxGroupTrack>>>;
            static fn GetSpawnableEventBoxGroupTypeTracksForTrackInfo(trackInfo: __il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_EventBoxGroupTrackInfo>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::TrackDefinitions::DataModels::EnvironmentTrackDefinitionModel_SpawnableEventBoxGroupTypeTrack>>>;
            inst fn GetToolbarTypesOnPage(page: crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackPage) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::BeatSaber::TrackDefinitions::DataModels::TrackToolbarType>>;
            ctor fn New(trackDefinition: __il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO>);
            inst fn _ctor(trackDefinition: __il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO>) = ".ctor";
            inst fn get_Item_BasicBeatmapEventType0(_cordl_type: crate::GlobalNamespace::BasicBeatmapEventType) -> __il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo> = "get_Item";
            inst fn get_Item_EnvironmentTracksDefinitionSO_BasicEventTrackPage2(page: crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackPage) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo>>> = "get_Item";
            inst fn get_Item_EventTrackDefinitionSO1(trackDefinition: __il::Gc<crate::BeatSaber::TrackDefinitions::EventTrackDefinitionSO>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo>>> = "get_Item";
            inst fn get_basicEventTrackInfos() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo>>>;
            inst fn get_beatmapTypeToTrackInfoMap() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo>>>>>;
            inst fn get_eventBoxGroupPageInfos() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_EventBoxGroupPageInfo>>>;
            inst fn get_groupIdToPageMap() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<i32, i32>>;
            inst fn get_groupIdToTrackInfo() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<i32, __il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_EventBoxGroupTrackInfo>>>;
            inst fn get_pageCount() -> i32;
            inst fn get_visibleTrackInfos() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo>>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+TrackDefinitions+DataModels+EnvironmentTrackDefinitionModel+SpawnableEventBoxGroupTrack"
)]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions.DataModels", "EnvironmentTrackDefinitionModel/SpawnableEventBoxGroupTrack", feature = "BeatSaber+TrackDefinitions+DataModels+EnvironmentTrackDefinitionModel+SpawnableEventBoxGroupTrack")]
    class EnvironmentTrackDefinitionModel_SpawnableEventBoxGroupTrack: __il::Il2CppObject {
        fields {
            pub lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>,
            pub groupName: __il::Gc<__il::Il2CppString>,
            pub tracksCount: i32,
            pub eventBoxGroupTracks: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::TrackDefinitions::DataModels::EnvironmentTrackDefinitionModel_SpawnableEventBoxGroupTypeTrack>>>,
        }
        methods {
            ctor fn New(lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>, groupName: __il::Gc<__il::Il2CppString>, tracksCount: i32, eventBoxGroupTracks: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::TrackDefinitions::DataModels::EnvironmentTrackDefinitionModel_SpawnableEventBoxGroupTypeTrack>>>);
            inst fn _ctor(lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>, groupName: __il::Gc<__il::Il2CppString>, tracksCount: i32, eventBoxGroupTracks: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::TrackDefinitions::DataModels::EnvironmentTrackDefinitionModel_SpawnableEventBoxGroupTypeTrack>>>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+TrackDefinitions+DataModels+EnvironmentTrackDefinitionModel+SpawnableEventBoxGroupTypeTrack"
)]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions.DataModels", "EnvironmentTrackDefinitionModel/SpawnableEventBoxGroupTypeTrack", feature = "BeatSaber+TrackDefinitions+DataModels+EnvironmentTrackDefinitionModel+SpawnableEventBoxGroupTypeTrack")]
    class EnvironmentTrackDefinitionModel_SpawnableEventBoxGroupTypeTrack: __il::Il2CppObject {
        fields {
            pub lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>,
            pub groupName: __il::Gc<__il::Il2CppString>,
            pub trackType: crate::BeatSaber::TrackDefinitions::DataModels::EventBoxGroupType,
        }
        methods {
            ctor fn New(lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>, groupName: __il::Gc<__il::Il2CppString>, trackType: crate::BeatSaber::TrackDefinitions::DataModels::EventBoxGroupType);
            inst fn _ctor(lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>, groupName: __il::Gc<__il::Il2CppString>, trackType: crate::BeatSaber::TrackDefinitions::DataModels::EventBoxGroupType) = ".ctor";
        }
    }
}
