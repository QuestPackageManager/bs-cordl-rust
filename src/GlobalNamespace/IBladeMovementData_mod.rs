use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBladeMovementData")]
cordl_type! {
    #[il2cpp("", "IBladeMovementData", feature = "IBladeMovementData")]
    interface IBladeMovementData {
        methods {
            virtual(0) fn get_bladeSpeed() -> f32;
            virtual(1) fn get_lastAddedData() -> crate::GlobalNamespace::BladeMovementDataElement;
            virtual(2) fn get_prevAddedData() -> crate::GlobalNamespace::BladeMovementDataElement;
        }
    }
}
