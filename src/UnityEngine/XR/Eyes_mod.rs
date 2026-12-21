use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+Eyes")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "Eyes", feature = "UnityEngine+XR+Eyes")]
    struct Eyes {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::Eyes>,
        }
        fields {
            pub m_DeviceId: u64,
            pub m_FeatureIndex: u32,
        }
        methods {
            inst fn Equals_Eyes1(other: crate::UnityEngine::XR::Eyes) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_deviceId() -> u64;
            inst fn get_featureIndex() -> u32;
        }
    }
}
