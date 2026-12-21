use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SphericalHarmonicsL2")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SphericalHarmonicsL2", feature = "UnityEngine+Rendering+SphericalHarmonicsL2")]
    struct SphericalHarmonicsL2 {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::SphericalHarmonicsL2>,
        }
        fields {
            pub shr0: f32,
            pub shr1: f32,
            pub shr2: f32,
            pub shr3: f32,
            pub shr4: f32,
            pub shr5: f32,
            pub shr6: f32,
            pub shr7: f32,
            pub shr8: f32,
            pub shg0: f32,
            pub shg1: f32,
            pub shg2: f32,
            pub shg3: f32,
            pub shg4: f32,
            pub shg5: f32,
            pub shg6: f32,
            pub shg7: f32,
            pub shg8: f32,
            pub shb0: f32,
            pub shb1: f32,
            pub shb2: f32,
            pub shb3: f32,
            pub shb4: f32,
            pub shb5: f32,
            pub shb6: f32,
            pub shb7: f32,
            pub shb8: f32,
        }
        methods {
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Rendering::SphericalHarmonicsL2>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SphericalHarmonicsL2_1(other: crate::UnityEngine::Rendering::SphericalHarmonicsL2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_Item(rgb: i32, coefficient: i32) -> f32;
            static fn op_Equality(lhs: crate::UnityEngine::Rendering::SphericalHarmonicsL2, rhs: crate::UnityEngine::Rendering::SphericalHarmonicsL2) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::Rendering::SphericalHarmonicsL2, rhs: crate::UnityEngine::Rendering::SphericalHarmonicsL2) -> bool;
            inst fn set_Item(rgb: i32, coefficient: i32, value: f32);
        }
    }
}
