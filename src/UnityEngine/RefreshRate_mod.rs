use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RefreshRate")]
cordl_type! {
    #[il2cpp("UnityEngine", "RefreshRate", feature = "UnityEngine+RefreshRate")]
    struct RefreshRate {
        implements {
            crate::System::IComparable_1<crate::UnityEngine::RefreshRate>,
            crate::System::IEquatable_1<crate::UnityEngine::RefreshRate>,
        }
        fields {
            pub numerator: u32,
            pub denominator: u32,
        }
        methods {
            inst fn CompareTo(other: crate::UnityEngine::RefreshRate) -> i32;
            inst fn Equals(other: crate::UnityEngine::RefreshRate) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_value() -> f64;
        }
    }
}
