use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+LaunchType")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "LaunchType")]
    enum LaunchType: i32 {
        Coordinated = 3i32,
        Deeplink = 4i32,
        Invite = 2i32,
        Normal = 1i32,
        Unknown = 0i32,
    }
}
