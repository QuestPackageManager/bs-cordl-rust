use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+UserPresenceStatus")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "UserPresenceStatus")]
    enum UserPresenceStatus: i32 {
        Offline = 2i32,
        Online = 1i32,
        Unknown = 0i32,
    }
}
