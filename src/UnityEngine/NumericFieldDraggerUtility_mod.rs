use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+NumericFieldDraggerUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "NumericFieldDraggerUtility", feature = "UnityEngine+NumericFieldDraggerUtility")]
    class NumericFieldDraggerUtility: __il::Il2CppObject {
        methods {
            static fn Acceleration(shiftPressed: bool, altPressed: bool) -> f32;
            static fn CalculateFloatDragSensitivity_f64_0(value: f64) -> f64 = "CalculateFloatDragSensitivity";
            static fn CalculateFloatDragSensitivity_f64_f64_1(value: f64, minValue: f64, maxValue: f64) -> f64 = "CalculateFloatDragSensitivity";
            static fn CalculateIntDragSensitivity_f64_2(value: f64) -> f64 = "CalculateIntDragSensitivity";
            static fn CalculateIntDragSensitivity_i64_0(value: i64) -> i64 = "CalculateIntDragSensitivity";
            static fn CalculateIntDragSensitivity_i64_i64_i64_3(value: i64, minValue: i64, maxValue: i64) -> i64 = "CalculateIntDragSensitivity";
            static fn CalculateIntDragSensitivity_u64_1(value: u64) -> u64 = "CalculateIntDragSensitivity";
            static fn NiceDelta(deviceDelta: crate::UnityEngine::Vector2, acceleration: f32) -> f32;
        }
    }
}
