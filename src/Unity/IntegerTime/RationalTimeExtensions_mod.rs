use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IntegerTime+RationalTimeExtensions")]
cordl_type! {
    #[il2cpp("Unity.IntegerTime", "RationalTimeExtensions", feature = "Unity+IntegerTime+RationalTimeExtensions")]
    class RationalTimeExtensions: __il::Il2CppObject {
        methods {
            static fn Convert(_cordl_time: crate::Unity::IntegerTime::RationalTime, rate: crate::Unity::IntegerTime::RationalTime_TicksPerSecond) -> crate::Unity::IntegerTime::RationalTime;
            static fn Convert_Injected(_cordl_time: __il::ByRef<crate::Unity::IntegerTime::RationalTime>, rate: __il::ByRef<crate::Unity::IntegerTime::RationalTime_TicksPerSecond>, ret: __il::ByRefMut<crate::Unity::IntegerTime::RationalTime>);
        }
    }
}
