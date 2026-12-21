use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IntegerTime+DiscreteTime")]
cordl_type! {
    #[il2cpp("Unity.IntegerTime", "DiscreteTime", feature = "Unity+IntegerTime+DiscreteTime")]
    struct DiscreteTime {
        implements {
            crate::System::IComparable_1<crate::Unity::IntegerTime::DiscreteTime>,
            crate::System::IEquatable_1<crate::Unity::IntegerTime::DiscreteTime>,
            crate::System::IFormattable,
        }
        fields {
            pub Value: i64,
        }
        methods {
            inst fn CompareTo(other: crate::Unity::IntegerTime::DiscreteTime) -> i32;
            inst fn Equals_DiscreteTime0(rhs: crate::Unity::IntegerTime::DiscreteTime) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn FromTicks(v: i64) -> crate::Unity::IntegerTime::DiscreteTime;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_f32_0(v: f32) = ".ctor";
            inst fn _ctor_f64_1(v: f64) = ".ctor";
            inst fn _ctor_i64_i32_2(v: i64, _cordl__: i32) = ".ctor";
            static fn op_Addition(lhs: crate::Unity::IntegerTime::DiscreteTime, rhs: crate::Unity::IntegerTime::DiscreteTime) -> crate::Unity::IntegerTime::DiscreteTime;
            static fn op_Explicit_DiscreteTime0(d: crate::Unity::IntegerTime::DiscreteTime) -> f32 = "op_Explicit";
            static fn op_Explicit_DiscreteTime1(d: crate::Unity::IntegerTime::DiscreteTime) -> f64 = "op_Explicit";
            static fn op_GreaterThan(lhs: crate::Unity::IntegerTime::DiscreteTime, rhs: crate::Unity::IntegerTime::DiscreteTime) -> bool;
            static fn op_GreaterThanOrEqual(lhs: crate::Unity::IntegerTime::DiscreteTime, rhs: crate::Unity::IntegerTime::DiscreteTime) -> bool;
            static fn op_Inequality(lhs: crate::Unity::IntegerTime::DiscreteTime, rhs: crate::Unity::IntegerTime::DiscreteTime) -> bool;
            static fn op_Subtraction(lhs: crate::Unity::IntegerTime::DiscreteTime, rhs: crate::Unity::IntegerTime::DiscreteTime) -> crate::Unity::IntegerTime::DiscreteTime;
        }
    }
}
