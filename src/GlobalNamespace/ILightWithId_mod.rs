use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILightWithId")]
cordl_type! {
    #[il2cpp("", "ILightWithId", feature = "ILightWithId")]
    interface ILightWithId, contract = ILightWithId_Methods {
        methods {
            virtual(6) fn ColorWasSet(color: crate::UnityEngine::Color);
            virtual(1) fn __SetIsRegistered();
            virtual(2) fn __SetIsUnRegistered();
            virtual(5) fn get_elementId() -> i32;
            virtual(4) fn get_groupId() -> i32;
            virtual(0) fn get_isRegistered() -> bool;
            virtual(3) fn get_lightId() -> i32;
        }
    }
}
