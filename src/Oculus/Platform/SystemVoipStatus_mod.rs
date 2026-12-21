use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+SystemVoipStatus")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "SystemVoipStatus")]
    enum SystemVoipStatus: i32 {
        Active = 3i32,
        Suppressed = 2i32,
        Unavailable = 1i32,
        Unknown = 0i32,
    }
}
