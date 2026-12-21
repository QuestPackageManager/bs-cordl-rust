use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerPlayerLayout")]
cordl_type! {
    #[il2cpp("", "MultiplayerPlayerLayout")]
    enum MultiplayerPlayerLayout: i32 {
        Circle = 1i32,
        Duel = 2i32,
        NotDetermined = 0i32,
    }
}
