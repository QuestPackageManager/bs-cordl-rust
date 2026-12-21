use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+Hand")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "Hand", feature = "UnityEngine+XR+Hand")]
    struct Hand {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::Hand>,
        }
        fields {
            pub m_DeviceId: u64,
            pub m_FeatureIndex: u32,
        }
        methods {
            inst fn Equals_Hand1(other: crate::UnityEngine::XR::Hand) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_deviceId() -> u64;
            inst fn get_featureIndex() -> u32;
        }
    }
}
