use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+CIELabColor")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "CIELabColor", feature = "UnityEngine+ProBuilder+CIELabColor")]
    class CIELabColor: __il::Il2CppObject {
        fields {
            pub L: f32,
            pub a: f32,
            pub b: f32,
        }
        methods {
            static fn FromRGB(col: crate::UnityEngine::Color) -> __il::Gc<crate::UnityEngine::ProBuilder::CIELabColor>;
            static fn FromXYZ(xyz: __il::Gc<crate::UnityEngine::ProBuilder::XYZColor>) -> __il::Gc<crate::UnityEngine::ProBuilder::CIELabColor>;
            ctor fn New(L: f32, a: f32, b: f32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(L: f32, a: f32, b: f32) = ".ctor";
        }
    }
}
