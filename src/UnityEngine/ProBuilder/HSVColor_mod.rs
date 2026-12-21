use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+HSVColor")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "HSVColor", feature = "UnityEngine+ProBuilder+HSVColor")]
    class HSVColor: __il::Il2CppObject {
        fields {
            pub h: f32,
            pub s: f32,
            pub v: f32,
        }
        methods {
            static fn FromRGB(col: crate::UnityEngine::Color) -> __il::Gc<crate::UnityEngine::ProBuilder::HSVColor>;
            ctor fn New_f32_1(h: f32, s: f32, v: f32, sv_modifier: f32);
            ctor fn New_f32_f32_f32_0(h: f32, s: f32, v: f32);
            inst fn SqrDistance(InColor: __il::Gc<crate::UnityEngine::ProBuilder::HSVColor>) -> f32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_f32_1(h: f32, s: f32, v: f32, sv_modifier: f32) = ".ctor";
            inst fn _ctor_f32_f32_f32_0(h: f32, s: f32, v: f32) = ".ctor";
        }
    }
}
