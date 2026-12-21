use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Color")]
cordl_type! {
    #[il2cpp("UnityEngine", "Color", feature = "UnityEngine+Color")]
    struct Color {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Color>,
            crate::System::IFormattable,
        }
        fields {
            pub r: f32,
            pub g: f32,
            pub b: f32,
            pub a: f32,
        }
        methods {
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Color>) -> bool = "Equals";
            inst fn Equals_Color1(other: crate::UnityEngine::Color) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn HSVToRGB__cordl_bool1(H: f32, S: f32, V: f32, hdr: bool) -> crate::UnityEngine::Color = "HSVToRGB";
            static fn HSVToRGB_f32_f32_f32_0(H: f32, S: f32, V: f32) -> crate::UnityEngine::Color = "HSVToRGB";
            static fn Lerp(a: crate::UnityEngine::Color, b: crate::UnityEngine::Color, t: f32) -> crate::UnityEngine::Color;
            static fn LerpUnclamped(a: crate::UnityEngine::Color, b: crate::UnityEngine::Color, t: f32) -> crate::UnityEngine::Color;
            inst fn RGBMultiplied(multiplier: f32) -> crate::UnityEngine::Color;
            static fn RGBToHSV(rgbColor: crate::UnityEngine::Color, H: __il::ByRefMut<f32>, S: __il::ByRefMut<f32>, V: __il::ByRefMut<f32>);
            static fn RGBToHSVHelper(offset: f32, dominantcolor: f32, colorone: f32, colortwo: f32, H: __il::ByRefMut<f32>, S: __il::ByRefMut<f32>, V: __il::ByRefMut<f32>);
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider2(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_f32_0(r: f32, g: f32, b: f32, a: f32) = ".ctor";
            inst fn _ctor_f32_f32_f32_1(r: f32, g: f32, b: f32) = ".ctor";
            inst fn get_Item(index: i32) -> f32;
            static fn get_black() -> crate::UnityEngine::Color;
            static fn get_blue() -> crate::UnityEngine::Color;
            static fn get_clear() -> crate::UnityEngine::Color;
            static fn get_cyan() -> crate::UnityEngine::Color;
            inst fn get_gamma() -> crate::UnityEngine::Color;
            static fn get_gray() -> crate::UnityEngine::Color;
            static fn get_gray5() -> crate::UnityEngine::Color;
            inst fn get_grayscale() -> f32;
            static fn get_green() -> crate::UnityEngine::Color;
            static fn get_grey() -> crate::UnityEngine::Color;
            inst fn get_linear() -> crate::UnityEngine::Color;
            static fn get_magenta() -> crate::UnityEngine::Color;
            inst fn get_maxColorComponent() -> f32;
            static fn get_red() -> crate::UnityEngine::Color;
            static fn get_white() -> crate::UnityEngine::Color;
            static fn get_yellow() -> crate::UnityEngine::Color;
            static fn op_Addition(a: crate::UnityEngine::Color, b: crate::UnityEngine::Color) -> crate::UnityEngine::Color;
            static fn op_Division(a: crate::UnityEngine::Color, b: f32) -> crate::UnityEngine::Color;
            static fn op_Equality(lhs: crate::UnityEngine::Color, rhs: crate::UnityEngine::Color) -> bool;
            static fn op_Implicit_Color0(c: crate::UnityEngine::Color) -> crate::UnityEngine::Vector4 = "op_Implicit";
            static fn op_Implicit_Vector4_1(v: crate::UnityEngine::Vector4) -> crate::UnityEngine::Color = "op_Implicit";
            static fn op_Inequality(lhs: crate::UnityEngine::Color, rhs: crate::UnityEngine::Color) -> bool;
            static fn op_Multiply_Color_Color0(a: crate::UnityEngine::Color, b: crate::UnityEngine::Color) -> crate::UnityEngine::Color = "op_Multiply";
            static fn op_Multiply_Color_f32_1(a: crate::UnityEngine::Color, b: f32) -> crate::UnityEngine::Color = "op_Multiply";
            static fn op_Multiply_f32_Color2(b: f32, a: crate::UnityEngine::Color) -> crate::UnityEngine::Color = "op_Multiply";
            static fn op_Subtraction(a: crate::UnityEngine::Color, b: crate::UnityEngine::Color) -> crate::UnityEngine::Color;
        }
    }
}
