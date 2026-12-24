use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightColorGroup")]
cordl_type! {
    #[il2cpp("", "LightColorGroup", feature = "LightColorGroup")]
    class LightColorGroup: crate::GlobalNamespace::LightGroupSubsystem, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IEditTimeValidated,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
