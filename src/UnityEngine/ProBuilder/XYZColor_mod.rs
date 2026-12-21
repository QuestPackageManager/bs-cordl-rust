use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+XYZColor")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "XYZColor", feature = "UnityEngine+ProBuilder+XYZColor")]
    class XYZColor: __il::Il2CppObject {
        fields {
            pub x: f32,
            pub y: f32,
            pub z: f32,
        }
        methods {
            static fn FromRGB_Color0(col: crate::UnityEngine::Color) -> __il::Gc<crate::UnityEngine::ProBuilder::XYZColor> = "FromRGB";
            static fn FromRGB_f32_f32_f32_1(R: f32, G: f32, B: f32) -> __il::Gc<crate::UnityEngine::ProBuilder::XYZColor> = "FromRGB";
            ctor fn New(x: f32, y: f32, z: f32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(x: f32, y: f32, z: f32) = ".ctor";
        }
    }
}
