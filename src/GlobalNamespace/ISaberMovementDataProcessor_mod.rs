use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISaberMovementDataProcessor")]
cordl_type! {
    #[il2cpp("", "ISaberMovementDataProcessor", feature = "ISaberMovementDataProcessor")]
    interface ISaberMovementDataProcessor {
        methods {
            virtual(0) fn ProcessNewData(newData: crate::GlobalNamespace::BladeMovementDataElement, prevData: crate::GlobalNamespace::BladeMovementDataElement, prevDataAreValid: bool);
        }
    }
}
