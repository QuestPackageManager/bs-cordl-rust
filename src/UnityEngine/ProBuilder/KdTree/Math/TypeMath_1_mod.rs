use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+Math+TypeMath_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree.Math", "TypeMath`1", feature = "UnityEngine+ProBuilder+KdTree+Math+TypeMath_1")]
    class TypeMath_1<T>: __il::Il2CppObject, contract = TypeMath_1_Methods {
        implements {
            crate::UnityEngine::ProBuilder::KdTree::ITypeMath_1<T>,
        }
        methods {
            abstract(26) fn Add(a: T, b: T) -> T;
            virtual(20) fn AreEqual_Il2CppArray_Il2CppArray1(a: __il::Gc<__il::Il2CppArray<T>>, b: __il::Gc<__il::Il2CppArray<T>>) -> bool = "AreEqual";
            abstract(19) fn AreEqual_T_T0(a: T, b: T) -> bool = "AreEqual";
            abstract(18) fn Compare(a: T, b: T) -> i32;
            abstract(29) fn DistanceSquaredBetweenPoints(a: __il::Gc<__il::Il2CppArray<T>>, b: __il::Gc<__il::Il2CppArray<T>>) -> T;
            inst fn Max(a: T, b: T) -> T;
            inst fn Min(a: T, b: T) -> T;
            abstract(28) fn Multiply(a: T, b: T) -> T;
            ctor fn New();
            abstract(27) fn Subtract(a: T, b: T) -> T;
            inst fn _ctor() = ".ctor";
            abstract(22) fn get_MaxValue() -> T;
            abstract(21) fn get_MinValue() -> T;
            abstract(24) fn get_NegativeInfinity() -> T;
            abstract(25) fn get_PositiveInfinity() -> T;
            abstract(23) fn get_Zero() -> T;
        }
    }
}
