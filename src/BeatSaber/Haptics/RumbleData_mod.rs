use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Haptics+RumbleData")]
cordl_type! {
    #[il2cpp("BeatSaber.Haptics", "RumbleData", feature = "BeatSaber+Haptics+RumbleData")]
    class RumbleData: __il::Il2CppObject {
        fields {
            pub active: bool,
            pub continuous: bool,
            pub strength: f32,
            pub endTime: f32,
            pub frequency: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
