use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+Math+FloatMath")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree.Math", "FloatMath", feature = "UnityEngine+ProBuilder+KdTree+Math+FloatMath")]
    class FloatMath: crate::UnityEngine::ProBuilder::KdTree::Math::TypeMath_1<f32> {
        methods {
            virtual(26) fn Add(a: f32, b: f32) -> f32;
            virtual(19) fn AreEqual(a: f32, b: f32) -> bool;
            virtual(18) fn Compare(a: f32, b: f32) -> i32;
            virtual(29) fn DistanceSquaredBetweenPoints(a: __il::Gc<__il::Il2CppArray<f32>>, b: __il::Gc<__il::Il2CppArray<f32>>) -> f32;
            virtual(28) fn Multiply(a: f32, b: f32) -> f32;
            ctor fn New();
            virtual(27) fn Subtract(a: f32, b: f32) -> f32;
            inst fn _ctor() = ".ctor";
            virtual(22) fn get_MaxValue() -> f32;
            virtual(21) fn get_MinValue() -> f32;
            virtual(24) fn get_NegativeInfinity() -> f32;
            virtual(25) fn get_PositiveInfinity() -> f32;
            virtual(23) fn get_Zero() -> f32;
        }
    }
}
