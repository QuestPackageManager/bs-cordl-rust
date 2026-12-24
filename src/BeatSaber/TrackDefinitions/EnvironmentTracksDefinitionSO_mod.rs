use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO")]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions", "EnvironmentTracksDefinitionSO", feature = "BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO")]
    class EnvironmentTracksDefinitionSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _environmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>,
            pub _basicEventTrackInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo>>>,
            pub _eventBoxGroupPageInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_EventBoxGroupPageInfo>>>,
        }
        types {
            #[cfg(feature = "BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+BasicEventTrackInfo")]
            pub BasicEventTrackInfo = crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo;
            #[cfg(feature = "BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+BasicEventTrackPage")]
            pub BasicEventTrackPage = crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackPage;
            #[cfg(feature = "BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+EventBoxGroupPageInfo")]
            pub EventBoxGroupPageInfo = crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_EventBoxGroupPageInfo;
            #[cfg(feature = "BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+EventBoxGroupTrackInfo")]
            pub EventBoxGroupTrackInfo = crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_EventBoxGroupTrackInfo;
            #[cfg(feature = "BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+OverrideDefaultLightAxis")]
            pub OverrideDefaultLightAxis = crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_OverrideDefaultLightAxis;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_basicEventTrackInfos() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackInfo>>>;
            inst fn get_environmentInfo() -> __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>;
            inst fn get_eventBoxGroupPageInfos() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_EventBoxGroupPageInfo>>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+BasicEventTrackInfo"
)]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions", "EnvironmentTracksDefinitionSO/BasicEventTrackInfo", feature = "BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+BasicEventTrackInfo")]
    class EnvironmentTracksDefinitionSO_BasicEventTrackInfo: __il::Il2CppObject {
        fields {
            pub _trackName: __il::Gc<__il::Il2CppString>,
            pub _beatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _trackToolbarType: crate::BeatSaber::TrackDefinitions::DataModels::TrackToolbarType,
            pub _trackDefinition: __il::Gc<crate::BeatSaber::TrackDefinitions::EventTrackDefinitionSO>,
            pub _basicEventTrackPage: crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackPage,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_basicBeatmapEventType() -> crate::GlobalNamespace::BasicBeatmapEventType;
            inst fn get_basicEventTrackPage() -> crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_BasicEventTrackPage;
            inst fn get_trackDefinition() -> __il::Gc<crate::BeatSaber::TrackDefinitions::EventTrackDefinitionSO>;
            inst fn get_trackName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_trackToolbarType() -> crate::BeatSaber::TrackDefinitions::DataModels::TrackToolbarType;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+BasicEventTrackPage"
)]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions", "EnvironmentTracksDefinitionSO/BasicEventTrackPage")]
    enum EnvironmentTracksDefinitionSO_BasicEventTrackPage: i32 {
        Count = 2i32,
        Page1 = 0i32,
        Page2 = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+EventBoxGroupPageInfo"
)]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions", "EnvironmentTracksDefinitionSO/EventBoxGroupPageInfo", feature = "BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+EventBoxGroupPageInfo")]
    class EnvironmentTracksDefinitionSO_EventBoxGroupPageInfo: __il::Il2CppObject {
        fields {
            pub _eventBoxGroupPageName: __il::Gc<__il::Il2CppString>,
            pub _eventBoxGroupTrackInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_EventBoxGroupTrackInfo>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_eventBoxGroupPageName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_eventBoxGroupTrackInfos() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_EventBoxGroupTrackInfo>>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+EventBoxGroupTrackInfo"
)]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions", "EnvironmentTracksDefinitionSO/EventBoxGroupTrackInfo", feature = "BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+EventBoxGroupTrackInfo")]
    class EnvironmentTracksDefinitionSO_EventBoxGroupTrackInfo: __il::Il2CppObject {
        fields {
            pub _groupName: __il::Gc<__il::Il2CppString>,
            pub _lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>,
            pub _showColorTrack: bool,
            pub _showRotationXTrack: bool,
            pub _showRotationYTrack: bool,
            pub _showRotationZTrack: bool,
            pub _overrideDefaultRotationAxis: crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_OverrideDefaultLightAxis,
            pub _showTranslationXTrack: bool,
            pub _showTranslationYTrack: bool,
            pub _showTranslationZTrack: bool,
            pub _overrideDefaultTranslationAxis: crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_OverrideDefaultLightAxis,
            pub _showFloatFxTrack: bool,
            pub _enableDuplicate: bool,
            pub _duplicationGroup: __il::Gc<crate::BeatSaber::TrackDefinitions::LightGroupDuplicationGroup>,
            pub _targetLightGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_enableDuplicate() -> bool;
            inst fn get_groupName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_lightGroup() -> __il::Gc<crate::GlobalNamespace::LightGroupSO>;
            inst fn get_overrideDefaultRotationAxis() -> crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_OverrideDefaultLightAxis;
            inst fn get_overrideDefaultTranslationAxis() -> crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO_OverrideDefaultLightAxis;
            inst fn get_showColorTrack() -> bool;
            inst fn get_showFloatFxTrack() -> bool;
            inst fn get_showRotationTrack() -> bool;
            inst fn get_showRotationXTrack() -> bool;
            inst fn get_showRotationYTrack() -> bool;
            inst fn get_showRotationZTrack() -> bool;
            inst fn get_showTranslationTrack() -> bool;
            inst fn get_showTranslationXTrack() -> bool;
            inst fn get_showTranslationYTrack() -> bool;
            inst fn get_showTranslationZTrack() -> bool;
            inst fn get_targetLightGroups() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>;
            inst fn set_groupName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_lightGroup(value: __il::Gc<crate::GlobalNamespace::LightGroupSO>);
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO+OverrideDefaultLightAxis"
)]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions", "EnvironmentTracksDefinitionSO/OverrideDefaultLightAxis")]
    enum EnvironmentTracksDefinitionSO_OverrideDefaultLightAxis: i32 {
        NoOverride = 0i32,
        X = 1i32,
        Y = 2i32,
        Z = 3i32,
    }
}
