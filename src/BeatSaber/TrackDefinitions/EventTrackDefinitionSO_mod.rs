use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+TrackDefinitions+EventTrackDefinitionSO")]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions", "EventTrackDefinitionSO", feature = "BeatSaber+TrackDefinitions+EventTrackDefinitionSO")]
    class EventTrackDefinitionSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _dataTransformationType: crate::BeatSaber::TrackDefinitions::EventTrackDefinitionSO_DataTransformationType,
            pub _markerType: crate::BeatSaber::TrackDefinitions::EventTrackDefinitionSO_MarkerType,
            pub _visible: bool,
            pub _needsFiltering: bool,
        }
        types {
            #[cfg(feature = "BeatSaber+TrackDefinitions+EventTrackDefinitionSO+DataTransformationType")]
            pub DataTransformationType = crate::BeatSaber::TrackDefinitions::EventTrackDefinitionSO_DataTransformationType;
            #[cfg(feature = "BeatSaber+TrackDefinitions+EventTrackDefinitionSO+MarkerType")]
            pub MarkerType = crate::BeatSaber::TrackDefinitions::EventTrackDefinitionSO_MarkerType;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_dataTransformation() -> crate::BeatSaber::TrackDefinitions::EventTrackDefinitionSO_DataTransformationType;
            inst fn get_markerType() -> crate::BeatSaber::TrackDefinitions::EventTrackDefinitionSO_MarkerType;
            inst fn get_needsFiltering() -> bool;
            inst fn get_visible() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+TrackDefinitions+EventTrackDefinitionSO+DataTransformationType"
)]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions", "EventTrackDefinitionSO/DataTransformationType")]
    enum EventTrackDefinitionSO_DataTransformationType: i32 {
        DeltaRotation = 2i32,
        Light = 1i32,
        NoTransformation = 0i32,
        Switch = 3i32,
        TurnOffValueDuration = 4i32,
        ValueDuration = 5i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+TrackDefinitions+EventTrackDefinitionSO+MarkerType")]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions", "EventTrackDefinitionSO/MarkerType")]
    enum EventTrackDefinitionSO_MarkerType: i32 {
        BasicMarker = 0i32,
        DurationMarker = 1i32,
        LightMarker = 2i32,
        TextMarker = 3i32,
        TooltipMarker = 4i32,
    }
}
