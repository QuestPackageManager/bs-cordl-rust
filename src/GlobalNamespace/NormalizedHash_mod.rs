use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NormalizedHash")]
cordl_type! {
    #[il2cpp("", "NormalizedHash", feature = "NormalizedHash")]
    class NormalizedHash: __il::Il2CppObject {
        consts {
            kHashMixer: u32 = 668265261u32;
        }
        methods {
            static fn Evaluate(seed: f64) -> f64;
        }
    }
}
