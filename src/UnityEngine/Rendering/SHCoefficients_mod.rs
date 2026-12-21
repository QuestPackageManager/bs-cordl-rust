use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SHCoefficients")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SHCoefficients", feature = "UnityEngine+Rendering+SHCoefficients")]
    struct SHCoefficients {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::SHCoefficients>,
        }
        fields {
            pub SHAr: crate::UnityEngine::Vector4,
            pub SHAg: crate::UnityEngine::Vector4,
            pub SHAb: crate::UnityEngine::Vector4,
            pub SHBr: crate::UnityEngine::Vector4,
            pub SHBg: crate::UnityEngine::Vector4,
            pub SHBb: crate::UnityEngine::Vector4,
            pub SHC: crate::UnityEngine::Vector4,
            pub ProbesOcclusion: crate::UnityEngine::Vector4,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SHCoefficients0(other: crate::UnityEngine::Rendering::SHCoefficients) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn GetSHA(sh: crate::UnityEngine::Rendering::SphericalHarmonicsL2, i: i32) -> crate::UnityEngine::Vector4;
            static fn GetSHB(sh: crate::UnityEngine::Rendering::SphericalHarmonicsL2, i: i32) -> crate::UnityEngine::Vector4;
            static fn GetSHC(sh: crate::UnityEngine::Rendering::SphericalHarmonicsL2) -> crate::UnityEngine::Vector4;
            inst fn _ctor_SphericalHarmonicsL2_0(sh: crate::UnityEngine::Rendering::SphericalHarmonicsL2) = ".ctor";
            inst fn _ctor_Vector4_1(sh: crate::UnityEngine::Rendering::SphericalHarmonicsL2, probesOcclusion: crate::UnityEngine::Vector4) = ".ctor";
            static fn op_Equality(left: crate::UnityEngine::Rendering::SHCoefficients, right: crate::UnityEngine::Rendering::SHCoefficients) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::Rendering::SHCoefficients, right: crate::UnityEngine::Rendering::SHCoefficients) -> bool;
        }
    }
}
