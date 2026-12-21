use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightRotationBeatmapEventData")]
cordl_type! {
    #[il2cpp("", "LightRotationBeatmapEventData", feature = "LightRotationBeatmapEventData")]
    class LightRotationBeatmapEventData: crate::GlobalNamespace::BeatmapEventData, fields_at = 0x3c {
        fields {
            pub _groupId_k__BackingField: i32,
            pub _elementId_k__BackingField: i32,
            pub _usePreviousEventValue_k__BackingField: bool,
            pub _easeType_k__BackingField: crate::GlobalNamespace::EaseType,
            pub _axis_k__BackingField: crate::GlobalNamespace::LightAxis,
            pub _loopCount_k__BackingField: i32,
            pub _rotationDirection_k__BackingField: crate::GlobalNamespace::LightRotationDirection,
            pub _rotation_k__BackingField: f32,
        }
        methods {
            inst fn ChangeRotation(rotation: f32);
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            virtual(8) fn GetDefault() -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(_cordl_time: f32, groupId: i32, elementId: i32, usePreviousEventValue: bool, easeType: crate::GlobalNamespace::EaseType, axis: crate::GlobalNamespace::LightAxis, rotation: f32, loopCount: i32, rotationDirection: crate::GlobalNamespace::LightRotationDirection);
            static fn SubtypeIdentifier(groupId: i32, elementId: i32, axis: crate::GlobalNamespace::LightAxis) -> i32;
            inst fn _ctor(_cordl_time: f32, groupId: i32, elementId: i32, usePreviousEventValue: bool, easeType: crate::GlobalNamespace::EaseType, axis: crate::GlobalNamespace::LightAxis, rotation: f32, loopCount: i32, rotationDirection: crate::GlobalNamespace::LightRotationDirection) = ".ctor";
            inst fn get_axis() -> crate::GlobalNamespace::LightAxis;
            inst fn get_easeType() -> crate::GlobalNamespace::EaseType;
            inst fn get_elementId() -> i32;
            inst fn get_groupId() -> i32;
            inst fn get_loopCount() -> i32;
            inst fn get_nextSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::LightRotationBeatmapEventData>;
            inst fn get_previousSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::LightRotationBeatmapEventData>;
            inst fn get_rotation() -> f32;
            inst fn get_rotationDirection() -> crate::GlobalNamespace::LightRotationDirection;
            inst fn get_usePreviousEventValue() -> bool;
            inst fn set_axis(value: crate::GlobalNamespace::LightAxis);
            inst fn set_easeType(value: crate::GlobalNamespace::EaseType);
            inst fn set_elementId(value: i32);
            inst fn set_groupId(value: i32);
            inst fn set_loopCount(value: i32);
            inst fn set_rotation(value: f32);
            inst fn set_rotationDirection(value: crate::GlobalNamespace::LightRotationDirection);
            inst fn set_usePreviousEventValue(value: bool);
        }
    }
}
