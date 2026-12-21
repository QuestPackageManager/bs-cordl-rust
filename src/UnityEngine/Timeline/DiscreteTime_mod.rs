use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+DiscreteTime")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "DiscreteTime", feature = "UnityEngine+Timeline+DiscreteTime")]
    struct DiscreteTime {
        implements {
            crate::System::IComparable,
        }
        fields {
            pub m_DiscreteTime: i64,
        }
        consts {
            k_Tick: f64 = 0.000000000001f64;
        }
        methods {
            inst fn CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            static fn DoubleToDiscreteTime(_cordl_time: f64) -> i64;
            inst fn Equals_DiscreteTime0(other: crate::UnityEngine::Timeline::DiscreteTime) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn FloatToDiscreteTime(_cordl_time: f32) -> i64;
            static fn FromTicks(ticks: i64) -> crate::UnityEngine::Timeline::DiscreteTime;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetNearestTick(_cordl_time: f64) -> i64;
            inst fn GetTick() -> i64;
            static fn IntToDiscreteTime(_cordl_time: i32) -> i64;
            static fn Max(lhs: crate::UnityEngine::Timeline::DiscreteTime, rhs: crate::UnityEngine::Timeline::DiscreteTime) -> crate::UnityEngine::Timeline::DiscreteTime;
            static fn Min(lhs: crate::UnityEngine::Timeline::DiscreteTime, rhs: crate::UnityEngine::Timeline::DiscreteTime) -> crate::UnityEngine::Timeline::DiscreteTime;
            inst fn OneTickAfter() -> crate::UnityEngine::Timeline::DiscreteTime;
            inst fn OneTickBefore() -> crate::UnityEngine::Timeline::DiscreteTime;
            static fn SnapToNearestTick_f32_1(_cordl_time: f32) -> f32 = "SnapToNearestTick";
            static fn SnapToNearestTick_f64_0(_cordl_time: f64) -> f64 = "SnapToNearestTick";
            static fn ToDouble(_cordl_time: i64) -> f64;
            static fn ToFloat(_cordl_time: i64) -> f32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_DiscreteTime0(_cordl_time: crate::UnityEngine::Timeline::DiscreteTime) = ".ctor";
            inst fn _ctor_f32_3(_cordl_time: f32) = ".ctor";
            inst fn _ctor_f64_2(_cordl_time: f64) = ".ctor";
            inst fn _ctor_i32_4(_cordl_time: i32) = ".ctor";
            inst fn _ctor_i32_f64_5(frame: i32, fps: f64) = ".ctor";
            inst fn _ctor_i64_1(_cordl_time: i64) = ".ctor";
            static fn get_tickValue() -> f64;
            static fn op_Addition(lhs: crate::UnityEngine::Timeline::DiscreteTime, rhs: crate::UnityEngine::Timeline::DiscreteTime) -> crate::UnityEngine::Timeline::DiscreteTime;
            static fn op_Equality(lhs: crate::UnityEngine::Timeline::DiscreteTime, rhs: crate::UnityEngine::Timeline::DiscreteTime) -> bool;
            static fn op_Explicit_DiscreteTime0(b: crate::UnityEngine::Timeline::DiscreteTime) -> f64 = "op_Explicit";
            static fn op_Explicit_DiscreteTime1(b: crate::UnityEngine::Timeline::DiscreteTime) -> f32 = "op_Explicit";
            static fn op_Explicit_DiscreteTime2(b: crate::UnityEngine::Timeline::DiscreteTime) -> i64 = "op_Explicit";
            static fn op_Explicit_f32_4(_cordl_time: f32) -> crate::UnityEngine::Timeline::DiscreteTime = "op_Explicit";
            static fn op_Explicit_f64_3(_cordl_time: f64) -> crate::UnityEngine::Timeline::DiscreteTime = "op_Explicit";
            static fn op_Explicit_i64_5(_cordl_time: i64) -> crate::UnityEngine::Timeline::DiscreteTime = "op_Explicit";
            static fn op_GreaterThan(lhs: crate::UnityEngine::Timeline::DiscreteTime, rhs: crate::UnityEngine::Timeline::DiscreteTime) -> bool;
            static fn op_GreaterThanOrEqual(lhs: crate::UnityEngine::Timeline::DiscreteTime, rhs: crate::UnityEngine::Timeline::DiscreteTime) -> bool;
            static fn op_Implicit(_cordl_time: i32) -> crate::UnityEngine::Timeline::DiscreteTime;
            static fn op_Inequality(lhs: crate::UnityEngine::Timeline::DiscreteTime, rhs: crate::UnityEngine::Timeline::DiscreteTime) -> bool;
            static fn op_LessThan(lhs: crate::UnityEngine::Timeline::DiscreteTime, rhs: crate::UnityEngine::Timeline::DiscreteTime) -> bool;
            static fn op_LessThanOrEqual(lhs: crate::UnityEngine::Timeline::DiscreteTime, rhs: crate::UnityEngine::Timeline::DiscreteTime) -> bool;
            static fn op_Subtraction(lhs: crate::UnityEngine::Timeline::DiscreteTime, rhs: crate::UnityEngine::Timeline::DiscreteTime) -> crate::UnityEngine::Timeline::DiscreteTime;
        }
    }
}
