use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+Math+DoubleMath")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree.Math", "DoubleMath", feature = "UnityEngine+ProBuilder+KdTree+Math+DoubleMath")]
    class DoubleMath: crate::UnityEngine::ProBuilder::KdTree::Math::TypeMath_1<f64> {
        methods {
            virtual(26) fn Add(a: f64, b: f64) -> f64;
            virtual(19) fn AreEqual(a: f64, b: f64) -> bool;
            virtual(18) fn Compare(a: f64, b: f64) -> i32;
            virtual(29) fn DistanceSquaredBetweenPoints(a: __il::Gc<__il::Il2CppArray<f64>>, b: __il::Gc<__il::Il2CppArray<f64>>) -> f64;
            virtual(28) fn Multiply(a: f64, b: f64) -> f64;
            ctor fn New();
            virtual(27) fn Subtract(a: f64, b: f64) -> f64;
            inst fn _ctor() = ".ctor";
            virtual(22) fn get_MaxValue() -> f64;
            virtual(21) fn get_MinValue() -> f64;
            virtual(24) fn get_NegativeInfinity() -> f64;
            virtual(25) fn get_PositiveInfinity() -> f64;
            virtual(23) fn get_Zero() -> f64;
        }
    }
}
