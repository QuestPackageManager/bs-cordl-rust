use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+LightRotationEventBox")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "LightRotationEventBox", feature = "BeatmapSaveDataVersion3+LightRotationEventBox")]
    class LightRotationEventBox: crate::BeatmapSaveDataVersion3::EventBox {
        fields {
            pub s: f32,
            pub t: crate::BeatmapSaveDataCommon::DistributionParamType,
            pub a: crate::BeatmapSaveDataCommon::Axis,
            pub r: i32,
            pub b: i32,
            pub i: crate::BeatmapSaveDataCommon::EaseType,
            pub l: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightRotationBaseData>>>,
        }
        methods {
            ctor fn New(indexFilter: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, rotationDistributionParam: f32, rotationDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, rotationDistributionShouldAffectFirstBaseEvent: bool, rotationDistributionEaseType: crate::BeatmapSaveDataCommon::EaseType, axis: crate::BeatmapSaveDataCommon::Axis, flipRotation: bool, lightRotationBaseDataList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightRotationBaseData>>>);
            inst fn _ctor(indexFilter: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, rotationDistributionParam: f32, rotationDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, rotationDistributionShouldAffectFirstBaseEvent: bool, rotationDistributionEaseType: crate::BeatmapSaveDataCommon::EaseType, axis: crate::BeatmapSaveDataCommon::Axis, flipRotation: bool, lightRotationBaseDataList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightRotationBaseData>>>) = ".ctor";
            inst fn get_axis() -> crate::BeatmapSaveDataCommon::Axis;
            inst fn get_flipRotation() -> bool;
            inst fn get_lightRotationBaseDataList() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightRotationBaseData>>>;
            inst fn get_rotationDistributionEaseType() -> crate::BeatmapSaveDataCommon::EaseType;
            inst fn get_rotationDistributionParam() -> f32;
            inst fn get_rotationDistributionParamType() -> crate::BeatmapSaveDataCommon::DistributionParamType;
            inst fn get_rotationDistributionShouldAffectFirstBaseEvent() -> bool;
        }
    }
}
