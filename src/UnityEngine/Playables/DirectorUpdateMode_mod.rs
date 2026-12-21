use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+DirectorUpdateMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "DirectorUpdateMode")]
    enum DirectorUpdateMode: i32 {
        DSPClock = 0i32,
        GameTime = 1i32,
        Manual = 3i32,
        UnscaledGameTime = 2i32,
    }
}
