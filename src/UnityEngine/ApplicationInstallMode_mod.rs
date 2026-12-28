use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ApplicationInstallMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "ApplicationInstallMode")]
    enum ApplicationInstallMode: i32 {
        Unknown = 0i32,
        Store = 1i32,
        DeveloperBuild = 2i32,
        Adhoc = 3i32,
        Enterprise = 4i32,
        Editor = 5i32,
    }
}
