use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LufsMetering+LoudnessData")]
cordl_type! {
    #[il2cpp("LufsMetering", "LoudnessData", feature = "LufsMetering+LoudnessData")]
    struct LoudnessData {
        fields {
            pub lufs: f32,
            pub blockDuration: f32,
            pub momentaryValues: __il::Gc<__il::Il2CppArray<f32>>,
        }
        methods {
            inst fn _ctor(lufs: f32, momentaryValues: __il::Gc<__il::Il2CppArray<f32>>, blockDuration: f32) = ".ctor";
        }
    }
}
