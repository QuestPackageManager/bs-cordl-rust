use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Hashes")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Hashes", feature = "UnityEngine+UIElements+Hashes")]
    struct Hashes {
        fields {
            pub hashes: crate::UnityEngine::UIElements::Hashes__hashes_e__FixedBuffer,
        }
        consts {
            kSize: i32 = 4i32;
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Hashes+_hashes_e__FixedBuffer")]
            pub _hashes_e__FixedBuffer = crate::UnityEngine::UIElements::Hashes__hashes_e__FixedBuffer;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Hashes+_hashes_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Hashes/<hashes>e__FixedBuffer", feature = "UnityEngine+UIElements+Hashes+_hashes_e__FixedBuffer")]
    struct Hashes__hashes_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i32,
            __cordl_padding: crate::__cordl::Padding<12, u8>,
        }
    }
}
