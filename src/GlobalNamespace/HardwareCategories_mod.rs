use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HardwareCategories")]
cordl_type! {
    #[il2cpp("", "HardwareCategories", feature = "HardwareCategories")]
    class HardwareCategories: __il::Il2CppObject {
        methods {
            static fn GetHardwareCategory() -> crate::GlobalNamespace::HardwareCategory;
            static fn GetHardwareCategoryWithEditorOverride() -> crate::GlobalNamespace::HardwareCategory;
        }
    }
}
