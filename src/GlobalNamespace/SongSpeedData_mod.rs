use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongSpeedData")]
cordl_type! {
    #[il2cpp("", "SongSpeedData", feature = "SongSpeedData")]
    class SongSpeedData: __il::Il2CppObject {
        fields {
            pub speedMul: f32,
        }
        methods {
            ctor fn New(speedMul: f32);
            inst fn _ctor(speedMul: f32) = ".ctor";
        }
    }
}
