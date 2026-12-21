use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Resolution")]
cordl_type! {
    #[il2cpp("UnityEngine", "Resolution", feature = "UnityEngine+Resolution")]
    struct Resolution {
        fields {
            pub m_Width: i32,
            pub m_Height: i32,
            pub m_RefreshRate: crate::UnityEngine::RefreshRate,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_height() -> i32;
            inst fn get_refreshRateRatio() -> crate::UnityEngine::RefreshRate;
            inst fn get_width() -> i32;
        }
    }
}
