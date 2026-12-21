use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioHelpers")]
cordl_type! {
    #[il2cpp("", "AudioHelpers", feature = "AudioHelpers")]
    class AudioHelpers: __il::Il2CppObject {
        methods {
            static fn DBToNormalizedVolume(db: f32) -> f32;
            static fn NormalizedVolumeToDB(normalizedVolume: f32) -> f32;
        }
    }
}
