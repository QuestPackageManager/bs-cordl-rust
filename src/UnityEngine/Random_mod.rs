use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Random")]
cordl_type! {
    #[il2cpp("UnityEngine", "Random", feature = "UnityEngine+Random")]
    class Random: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Random+State")]
            pub State = crate::UnityEngine::Random_State;
        }
        methods {
            static fn ColorHSV_0() -> crate::UnityEngine::Color = "ColorHSV";
            static fn ColorHSV_f32_f32_f32_f32_f32_f32_f32_f32_1(hueMin: f32, hueMax: f32, saturationMin: f32, saturationMax: f32, valueMin: f32, valueMax: f32, alphaMin: f32, alphaMax: f32) -> crate::UnityEngine::Color = "ColorHSV";
            static fn InitState(seed: i32);
            static fn RandomRangeInt(minInclusive: i32, maxExclusive: i32) -> i32;
            static fn Range_f32_f32_0(minInclusive: f32, maxInclusive: f32) -> f32 = "Range";
            static fn Range_i32_i32_1(minInclusive: i32, maxExclusive: i32) -> i32 = "Range";
            static fn get_onUnitSphere() -> crate::UnityEngine::Vector3;
            static fn get_onUnitSphere_Injected(ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn get_rotation() -> crate::UnityEngine::Quaternion;
            static fn get_rotation_Injected(ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn get_state() -> crate::UnityEngine::Random_State;
            static fn get_state_Injected(ret: __il::ByRefMut<crate::UnityEngine::Random_State>);
            static fn get_value() -> f32;
            static fn set_state(value: crate::UnityEngine::Random_State);
            static fn set_state_Injected(value: __il::ByRef<crate::UnityEngine::Random_State>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Random+State")]
cordl_type! {
    #[il2cpp("UnityEngine", "Random/State", feature = "UnityEngine+Random+State")]
    struct Random_State {
        fields {
            pub s0: i32,
            pub s1: i32,
            pub s2: i32,
            pub s3: i32,
        }
    }
}
