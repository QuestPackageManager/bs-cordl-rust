use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISaberMovementData")]
cordl_type! {
    #[il2cpp("", "ISaberMovementData", feature = "ISaberMovementData")]
    interface ISaberMovementData, contract = ISaberMovementData_Methods {
        methods {
            virtual(1) fn AddDataProcessor(dataProcessor: __il::Gc<crate::GlobalNamespace::ISaberMovementDataProcessor>);
            virtual(5) fn ComputeSwingRating_1() -> f32 = "ComputeSwingRating";
            virtual(4) fn ComputeSwingRating_f32_0(overrideSegmentAngle: f32) -> f32 = "ComputeSwingRating";
            virtual(2) fn RemoveDataProcessor(dataProcessor: __il::Gc<crate::GlobalNamespace::ISaberMovementDataProcessor>);
            virtual(3) fn RequestLastDataProcessing(dataProcessor: __il::Gc<crate::GlobalNamespace::ISaberMovementDataProcessor>);
            virtual(0) fn get_lastAddedData() -> crate::GlobalNamespace::BladeMovementDataElement;
        }
    }
}
