use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBpmController")]
cordl_type! {
    #[il2cpp("", "IBpmController", feature = "IBpmController")]
    interface IBpmController, contract = IBpmController_Methods {
        methods {
            virtual(0) fn get_currentBpm() -> f32;
            virtual(1) fn get_oneBeatDuration() -> f32;
        }
    }
}
