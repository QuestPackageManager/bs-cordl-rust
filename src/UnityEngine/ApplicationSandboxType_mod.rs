use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ApplicationSandboxType")]
cordl_type! {
    #[il2cpp("UnityEngine", "ApplicationSandboxType")]
    enum ApplicationSandboxType: i32 {
        NotSandboxed = 1i32,
        SandboxBroken = 3i32,
        Sandboxed = 2i32,
        Unknown = 0i32,
    }
}
