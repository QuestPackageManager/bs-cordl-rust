use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+CompilerServices+Constant")]
cordl_type! {
    #[il2cpp("Unity.Burst.CompilerServices", "Constant", feature = "Unity+Burst+CompilerServices+Constant")]
    class Constant: __il::Il2CppObject {
        methods {
            static fn IsConstantExpression_Il2CppObject1(t: __il::Gc<__il::Il2CppObject>) -> bool = "IsConstantExpression";
            static fn IsConstantExpression_T0<T>(t: T) -> bool = "IsConstantExpression";
        }
    }
}
