use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SphericalHarmonicsL1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SphericalHarmonicsL1", feature = "UnityEngine+Rendering+SphericalHarmonicsL1")]
    struct SphericalHarmonicsL1 {
        fields {
            pub shAr: crate::UnityEngine::Vector4,
            pub shAg: crate::UnityEngine::Vector4,
            pub shAb: crate::UnityEngine::Vector4,
        }
        methods {
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn op_Addition(lhs: crate::UnityEngine::Rendering::SphericalHarmonicsL1, rhs: crate::UnityEngine::Rendering::SphericalHarmonicsL1) -> crate::UnityEngine::Rendering::SphericalHarmonicsL1;
            static fn op_Division(lhs: crate::UnityEngine::Rendering::SphericalHarmonicsL1, rhs: f32) -> crate::UnityEngine::Rendering::SphericalHarmonicsL1;
            static fn op_Equality(lhs: crate::UnityEngine::Rendering::SphericalHarmonicsL1, rhs: crate::UnityEngine::Rendering::SphericalHarmonicsL1) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::Rendering::SphericalHarmonicsL1, rhs: crate::UnityEngine::Rendering::SphericalHarmonicsL1) -> bool;
            static fn op_Multiply(lhs: crate::UnityEngine::Rendering::SphericalHarmonicsL1, rhs: f32) -> crate::UnityEngine::Rendering::SphericalHarmonicsL1;
            static fn op_Subtraction(lhs: crate::UnityEngine::Rendering::SphericalHarmonicsL1, rhs: crate::UnityEngine::Rendering::SphericalHarmonicsL1) -> crate::UnityEngine::Rendering::SphericalHarmonicsL1;
        }
    }
}
