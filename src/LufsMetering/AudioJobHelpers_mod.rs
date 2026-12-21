use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LufsMetering+AudioJobHelpers")]
cordl_type! {
    #[il2cpp("LufsMetering", "AudioJobHelpers", feature = "LufsMetering+AudioJobHelpers")]
    class AudioJobHelpers: __il::Il2CppObject {
        methods {
            static fn GetHighPassDeManCoefficients(quality: f32, frequency: f32, rate: f32) -> crate::LufsMetering::FilterCoefficients;
            static fn GetHighShelfDeManCoefficients(gain: f32, quality: f32, frequency: f32, rate: f32) -> crate::LufsMetering::FilterCoefficients;
        }
    }
}
