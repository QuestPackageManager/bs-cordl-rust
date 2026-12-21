use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+UISelectionState")]
cordl_type! {
    #[il2cpp("HMUI", "UISelectionState")]
    enum UISelectionState: i32 {
        Disabled = 5i32,
        Highlighted = 1i32,
        Normal = 0i32,
        Pressed = 2i32,
        Selected = 3i32,
        SelectedAndHighlighted = 4i32,
    }
}
