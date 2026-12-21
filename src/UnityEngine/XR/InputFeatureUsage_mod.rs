use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+InputFeatureUsage")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "InputFeatureUsage", feature = "UnityEngine+XR+InputFeatureUsage")]
    struct InputFeatureUsage {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::InputFeatureUsage>,
        }
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_InternalType: crate::UnityEngine::XR::InputFeatureType,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputFeatureUsage1(other: crate::UnityEngine::XR::InputFeatureUsage) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_internalType() -> crate::UnityEngine::XR::InputFeatureType;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
