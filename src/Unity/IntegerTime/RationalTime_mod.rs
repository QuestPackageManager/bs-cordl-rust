use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IntegerTime+RationalTime")]
cordl_type! {
    #[il2cpp("Unity.IntegerTime", "RationalTime", feature = "Unity+IntegerTime+RationalTime")]
    struct RationalTime {
        fields {
            pub m_Count: i64,
            pub m_TicksPerSecond: crate::Unity::IntegerTime::RationalTime_TicksPerSecond,
        }
        types {
            #[cfg(feature = "Unity+IntegerTime+RationalTime+TicksPerSecond")]
            pub TicksPerSecond = crate::Unity::IntegerTime::RationalTime_TicksPerSecond;
        }
        methods {
            inst fn get_Count() -> i64;
            static fn op_Explicit(t: crate::Unity::IntegerTime::RationalTime) -> crate::Unity::IntegerTime::DiscreteTime;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+IntegerTime+RationalTime+TicksPerSecond")]
cordl_type! {
    #[il2cpp("Unity.IntegerTime", "RationalTime/TicksPerSecond", feature = "Unity+IntegerTime+RationalTime+TicksPerSecond")]
    struct RationalTime_TicksPerSecond {
        implements {
            crate::System::IEquatable_1<crate::Unity::IntegerTime::RationalTime_TicksPerSecond>,
        }
        fields {
            pub m_Numerator: u32,
            pub m_Denominator: u32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(rhs: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RationalTime_TicksPerSecond0(rhs: crate::Unity::IntegerTime::RationalTime_TicksPerSecond) -> bool = "Equals";
            static fn Gcd(a: u32, b: u32) -> u32;
            virtual(2) fn GetHashCode() -> i32;
            static fn Simplify(num: __il::ByRefMut<u32>, den: __il::ByRefMut<u32>);
            inst fn _ctor(num: u32, den: u32) = ".ctor";
        }
    }
}
