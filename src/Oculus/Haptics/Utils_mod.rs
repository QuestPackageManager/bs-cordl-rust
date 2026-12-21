use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Haptics+Utils")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "Utils", feature = "Oculus+Haptics+Utils")]
    class Utils: __il::Il2CppObject {
        methods {
            static fn ControllerToFfiController(controller: crate::Oculus::Haptics::Controller) -> crate::Oculus::Haptics::Ffi_Controller;
            static fn Map(input: i32, inMin: i32, inMax: i32, outMin: i32, outMax: i32) -> f32;
        }
    }
}
