use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberMovementData")]
cordl_type! {
    #[il2cpp("", "SaberMovementData", feature = "SaberMovementData")]
    class SaberMovementData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBladeMovementData,
            crate::GlobalNamespace::ISaberMovementData,
        }
        fields {
            pub _data: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BladeMovementDataElement>>,
            pub _dataProcessors: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISaberMovementDataProcessor>>>,
            pub _nextAddIndex: i32,
            pub _validCount: i32,
            pub _bladeSpeed: f32,
        }
        consts {
            kOutOfRangeBladeSpeed: f32 = 100f32;
            kSmoothDownBladeSpeedCoef: f32 = 2f32;
            kSmoothUpBladeSpeedCoef: f32 = 24f32;
        }
        methods {
            inst fn AddDataProcessor(dataProcessor: __il::Gc<crate::GlobalNamespace::ISaberMovementDataProcessor>);
            inst fn AddNewData(topPos: crate::UnityEngine::Vector3, bottomPos: crate::UnityEngine::Vector3, _cordl_time: f32);
            inst fn ComputeAdditionalData(topPos: crate::UnityEngine::Vector3, bottomPos: crate::UnityEngine::Vector3, idxOffset: i32, segmentNormal: __il::ByRefMut<crate::UnityEngine::Vector3>, segmentAngle: __il::ByRefMut<f32>);
            inst fn ComputeCutPlaneNormal() -> crate::UnityEngine::Vector3;
            inst fn ComputePlaneNormal(tp0: crate::UnityEngine::Vector3, bp0: crate::UnityEngine::Vector3, tp1: crate::UnityEngine::Vector3, bp1: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            inst fn ComputeSwingRating_1() -> f32 = "ComputeSwingRating";
            inst fn ComputeSwingRating__cordl_bool_f32_2(overrideSegmenAngle: bool, overrideValue: f32) -> f32 = "ComputeSwingRating";
            inst fn ComputeSwingRating_f32_0(overrideSegmentAngle: f32) -> f32 = "ComputeSwingRating";
            ctor fn New();
            inst fn RemoveDataProcessor(dataProcessor: __il::Gc<crate::GlobalNamespace::ISaberMovementDataProcessor>);
            inst fn RequestLastDataProcessing(dataProcessor: __il::Gc<crate::GlobalNamespace::ISaberMovementDataProcessor>);
            inst fn _ctor() = ".ctor";
            inst fn get_bladeSpeed() -> f32;
            inst fn get_lastAddedData() -> crate::GlobalNamespace::BladeMovementDataElement;
            inst fn get_prevAddedData() -> crate::GlobalNamespace::BladeMovementDataElement;
        }
    }
}
