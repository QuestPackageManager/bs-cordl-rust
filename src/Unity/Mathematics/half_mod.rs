use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+half")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "half", feature = "Unity+Mathematics+half")]
    struct half {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::half>,
            crate::System::IFormattable,
        }
        fields {
            pub value: u16,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_half0(rhs: crate::Unity::Mathematics::half) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_f32_1(v: f32) = ".ctor";
            inst fn _ctor_f64_2(v: f64) = ".ctor";
            inst fn _ctor_half0(x: crate::Unity::Mathematics::half) = ".ctor";
            static fn get_MaxValue() -> f32;
            static fn get_MaxValueAsHalf() -> crate::Unity::Mathematics::half;
            static fn get_MinValue() -> f32;
            static fn get_MinValueAsHalf() -> crate::Unity::Mathematics::half;
            static fn op_Equality(lhs: crate::Unity::Mathematics::half, rhs: crate::Unity::Mathematics::half) -> bool;
            static fn op_Explicit_f32_0(v: f32) -> crate::Unity::Mathematics::half = "op_Explicit";
            static fn op_Explicit_f64_1(v: f64) -> crate::Unity::Mathematics::half = "op_Explicit";
            static fn op_Implicit_half0(d: crate::Unity::Mathematics::half) -> f32 = "op_Implicit";
            static fn op_Implicit_half1(d: crate::Unity::Mathematics::half) -> f64 = "op_Implicit";
            static fn op_Inequality(lhs: crate::Unity::Mathematics::half, rhs: crate::Unity::Mathematics::half) -> bool;
        }
    }
}
