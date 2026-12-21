use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SphericalHarmonicsL2Utils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SphericalHarmonicsL2Utils", feature = "UnityEngine+Rendering+SphericalHarmonicsL2Utils")]
    class SphericalHarmonicsL2Utils: __il::Il2CppObject {
        methods {
            static fn GetCoefficient(sh: crate::UnityEngine::Rendering::SphericalHarmonicsL2, index: i32) -> crate::UnityEngine::Vector3;
            static fn GetL1(sh: crate::UnityEngine::Rendering::SphericalHarmonicsL2, L1_R: __il::ByRefMut<crate::UnityEngine::Vector3>, L1_G: __il::ByRefMut<crate::UnityEngine::Vector3>, L1_B: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn GetL2(sh: crate::UnityEngine::Rendering::SphericalHarmonicsL2, L2_0: __il::ByRefMut<crate::UnityEngine::Vector3>, L2_1: __il::ByRefMut<crate::UnityEngine::Vector3>, L2_2: __il::ByRefMut<crate::UnityEngine::Vector3>, L2_3: __il::ByRefMut<crate::UnityEngine::Vector3>, L2_4: __il::ByRefMut<crate::UnityEngine::Vector3>);
            ctor fn New();
            static fn SetCoefficient(sh: __il::ByRefMut<crate::UnityEngine::Rendering::SphericalHarmonicsL2>, index: i32, coefficient: crate::UnityEngine::Vector3);
            static fn SetL0(sh: __il::ByRefMut<crate::UnityEngine::Rendering::SphericalHarmonicsL2>, L0: crate::UnityEngine::Vector3);
            static fn SetL1(sh: __il::ByRefMut<crate::UnityEngine::Rendering::SphericalHarmonicsL2>, L1_R: crate::UnityEngine::Vector3, L1_G: crate::UnityEngine::Vector3, L1_B: crate::UnityEngine::Vector3);
            static fn SetL1B(sh: __il::ByRefMut<crate::UnityEngine::Rendering::SphericalHarmonicsL2>, L1_B: crate::UnityEngine::Vector3);
            static fn SetL1G(sh: __il::ByRefMut<crate::UnityEngine::Rendering::SphericalHarmonicsL2>, L1_G: crate::UnityEngine::Vector3);
            static fn SetL1R(sh: __il::ByRefMut<crate::UnityEngine::Rendering::SphericalHarmonicsL2>, L1_R: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
        }
    }
}
