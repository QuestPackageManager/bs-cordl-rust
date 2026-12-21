use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityOpus+OpusSignal")]
cordl_type! {
    #[il2cpp("UnityOpus", "OpusSignal")]
    enum OpusSignal: i32 {
        Auto = -1000i32,
        Music = 3002i32,
        Voice = 3001i32,
    }
}
