use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+BMPAlloc")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "BMPAlloc", feature = "UnityEngine+UIElements+UIR+BMPAlloc")]
    struct BMPAlloc {
        fields {
            pub page: i32,
            pub pageLine: u16,
            pub bitIndex: u8,
            pub ownedState: crate::UnityEngine::UIElements::UIR::OwnedState,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> bool;
            inst fn IsValid() -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
