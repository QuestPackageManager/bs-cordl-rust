use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HardwareCategory")]
cordl_type! {
    #[il2cpp("", "HardwareCategory")]
    enum HardwareCategory: i32 {
        MobileGPU = 5i32,
        Quest1 = 1i32,
        Quest2 = 2i32,
        Quest3 = 3i32,
        QuestPro = 4i32,
        Standalone = 0i32,
    }
}
