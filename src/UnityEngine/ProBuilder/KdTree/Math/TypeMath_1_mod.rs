use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+Math+TypeMath_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree.Math", "TypeMath`1", feature = "UnityEngine+ProBuilder+KdTree+Math+TypeMath_1")]
    class TypeMath_1<T>: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<T>,
        }
        methods {
            virtual(26) fn Add(a: T, b: T) -> T;
            virtual(20) fn AreEqual_Il2CppArray_Il2CppArray1(a: __il::Gc<__il::Il2CppArray<T>>, b: __il::Gc<__il::Il2CppArray<T>>) -> bool = "AreEqual";
            virtual(19) fn AreEqual_T_T0(a: T, b: T) -> bool = "AreEqual";
            virtual(18) fn Compare(a: T, b: T) -> i32;
            virtual(29) fn DistanceSquaredBetweenPoints(a: __il::Gc<__il::Il2CppArray<T>>, b: __il::Gc<__il::Il2CppArray<T>>) -> T;
            inst fn Max(a: T, b: T) -> T;
            inst fn Min(a: T, b: T) -> T;
            virtual(28) fn Multiply(a: T, b: T) -> T;
            ctor fn New();
            virtual(27) fn Subtract(a: T, b: T) -> T;
            inst fn _ctor() = ".ctor";
            virtual(22) fn get_MaxValue() -> T;
            virtual(21) fn get_MinValue() -> T;
            virtual(24) fn get_NegativeInfinity() -> T;
            virtual(25) fn get_PositiveInfinity() -> T;
            virtual(23) fn get_Zero() -> T;
        }
    }
}
