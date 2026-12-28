use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Color32")]
cordl_type! {
    #[il2cpp("UnityEngine", "Color32", feature = "UnityEngine+Color32")]
    struct Color32, default = zeroed {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Color32>,
            crate::System::IFormattable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<4, u32>,
        }
        accessors {
            safe fn rgba, set_rgba: i32 = 0x0;
            safe fn r, set_r: u8 = 0x0;
            safe fn g, set_g: u8 = 0x1;
            safe fn b, set_b: u8 = 0x2;
            safe fn a, set_a: u8 = 0x3;
        }
        methods {
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Color32>) -> bool = "Equals";
            inst fn Equals_Color32_1(other: crate::UnityEngine::Color32) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Lerp(a: crate::UnityEngine::Color32, b: crate::UnityEngine::Color32, t: f32) -> crate::UnityEngine::Color32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(r: u8, g: u8, b: u8, a: u8) = ".ctor";
            inst fn get_Item(index: i32) -> u8;
            static fn op_Implicit_Color0(c: crate::UnityEngine::Color) -> crate::UnityEngine::Color32 = "op_Implicit";
            static fn op_Implicit_Color32_1(c: crate::UnityEngine::Color32) -> crate::UnityEngine::Color = "op_Implicit";
        }
    }
}
