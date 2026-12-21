use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HardwareCategories")]
cordl_type! {
    #[il2cpp("", "HardwareCategories", feature = "HardwareCategories")]
    class HardwareCategories: __il::Il2CppObject {
        methods {
            static fn ClearPlatformOverride();
            static fn GetHardwareCategory() -> crate::GlobalNamespace::HardwareCategory;
            static fn GetHardwareCategoryWithEditorOverride() -> crate::GlobalNamespace::HardwareCategory;
            static fn GetPlatformOverride(hardwareCategory: __il::ByRefMut<crate::GlobalNamespace::HardwareCategory>) -> bool;
            static fn IsStandaloneMobileGPU(graphicsDeviceVendor: __il::Gc<__il::Il2CppString>, graphicsDeviceName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn SetPlatformOverride(hardwareCategory: crate::GlobalNamespace::HardwareCategory);
        }
    }
}
