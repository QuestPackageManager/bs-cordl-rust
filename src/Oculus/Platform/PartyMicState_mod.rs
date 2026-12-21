use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+PartyMicState")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "PartyMicState")]
    enum PartyMicState: i32 {
        App = 2i32,
        Inactive = 4i32,
        InputShared = 5i32,
        Mute = 3i32,
        Party = 1i32,
        Unknown = 0i32,
    }
}
