use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILevelRestartController")]
cordl_type! {
    #[il2cpp("", "ILevelRestartController", feature = "ILevelRestartController")]
    interface ILevelRestartController, contract = ILevelRestartController_Methods {
        methods {
            virtual(0) fn RestartLevel();
        }
    }
}
