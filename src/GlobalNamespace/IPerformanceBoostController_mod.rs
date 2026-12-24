use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IPerformanceBoostController")]
cordl_type! {
    #[il2cpp("", "IPerformanceBoostController", feature = "IPerformanceBoostController")]
    interface IPerformanceBoostController, contract = IPerformanceBoostController_Methods {
        methods {
            virtual(0) fn AskForBoost();
        }
    }
}
