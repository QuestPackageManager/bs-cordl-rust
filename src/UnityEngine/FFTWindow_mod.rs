use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+FFTWindow")]
cordl_type! {
    #[il2cpp("UnityEngine", "FFTWindow")]
    enum FFTWindow: i32 {
        Blackman = 4i32,
        BlackmanHarris = 5i32,
        Hamming = 2i32,
        Hanning = 3i32,
        Rectangular = 0i32,
        Triangle = 1i32,
    }
}
