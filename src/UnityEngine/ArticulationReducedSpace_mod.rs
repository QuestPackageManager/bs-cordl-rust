use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ArticulationReducedSpace")]
cordl_type! {
    #[il2cpp("UnityEngine", "ArticulationReducedSpace", feature = "UnityEngine+ArticulationReducedSpace")]
    struct ArticulationReducedSpace {
        fields {
            pub x: crate::UnityEngine::ArticulationReducedSpace__x_e__FixedBuffer,
            pub dofCount: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+ArticulationReducedSpace+_x_e__FixedBuffer")]
            pub _x_e__FixedBuffer = crate::UnityEngine::ArticulationReducedSpace__x_e__FixedBuffer;
        }
        methods {
            inst fn _ctor_f32_0(a: f32) = ".ctor";
            inst fn _ctor_f32_1(a: f32, b: f32) = ".ctor";
            inst fn _ctor_f32_f32_2(a: f32, b: f32, c: f32) = ".ctor";
            inst fn get_Item(i: i32) -> f32;
            inst fn set_Item(i: i32, value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ArticulationReducedSpace+_x_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "ArticulationReducedSpace/<x>e__FixedBuffer", feature = "UnityEngine+ArticulationReducedSpace+_x_e__FixedBuffer")]
    struct ArticulationReducedSpace__x_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<8, u8>,
        }
    }
}
