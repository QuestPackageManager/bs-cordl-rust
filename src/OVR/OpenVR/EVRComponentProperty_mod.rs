use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRComponentProperty")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRComponentProperty")]
    enum EVRComponentProperty: i32 {
        IsPressed = 8i32,
        IsScrolled = 16i32,
        IsStatic = 1i32,
        IsTouched = 4i32,
        IsVisible = 2i32,
    }
}
