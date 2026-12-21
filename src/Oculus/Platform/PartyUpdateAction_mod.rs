use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+PartyUpdateAction")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "PartyUpdateAction")]
    enum PartyUpdateAction: i32 {
        Invite = 3i32,
        Join = 1i32,
        Leave = 2i32,
        Uninvite = 4i32,
        Unknown = 0i32,
    }
}
