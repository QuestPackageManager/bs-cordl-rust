use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MenuScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("", "MenuScenesTransitionSetupData", feature = "MenuScenesTransitionSetupData")]
    class MenuScenesTransitionSetupData: crate::GlobalNamespace::ScenesTransitionSetupData {
        methods {
            inst fn Init();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
