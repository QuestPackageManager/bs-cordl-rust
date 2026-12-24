use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+ITypeMath_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree", "ITypeMath`1", feature = "UnityEngine+ProBuilder+KdTree+ITypeMath_1")]
    interface ITypeMath_1<T>, contract = ITypeMath_1_Methods {
        methods {
            virtual(7) fn Add(a: T, b: T) -> T;
            virtual(6) fn AreEqual_Il2CppArray_Il2CppArray1(a: __il::Gc<__il::Il2CppArray<T>>, b: __il::Gc<__il::Il2CppArray<T>>) -> bool = "AreEqual";
            virtual(5) fn AreEqual_T_T0(a: T, b: T) -> bool = "AreEqual";
            virtual(0) fn Compare(a: T, b: T) -> i32;
            virtual(13) fn DistanceSquaredBetweenPoints(a: __il::Gc<__il::Il2CppArray<T>>, b: __il::Gc<__il::Il2CppArray<T>>) -> T;
            virtual(4) fn Max(a: T, b: T) -> T;
            virtual(3) fn Min(a: T, b: T) -> T;
            virtual(9) fn Multiply(a: T, b: T) -> T;
            virtual(8) fn Subtract(a: T, b: T) -> T;
            virtual(2) fn get_MaxValue() -> T;
            virtual(1) fn get_MinValue() -> T;
            virtual(11) fn get_NegativeInfinity() -> T;
            virtual(12) fn get_PositiveInfinity() -> T;
            virtual(10) fn get_Zero() -> T;
        }
    }
}
