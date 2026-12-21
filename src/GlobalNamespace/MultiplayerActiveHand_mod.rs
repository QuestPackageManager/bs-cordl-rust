use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerActiveHand")]
cordl_type! {
    #[il2cpp("", "MultiplayerActiveHand")]
    enum MultiplayerActiveHand: u8 {
        Left = 1u8,
        None = 0u8,
        Right = 2u8,
    }
}
