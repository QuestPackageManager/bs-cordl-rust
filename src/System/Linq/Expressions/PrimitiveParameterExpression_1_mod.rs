use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+PrimitiveParameterExpression_1")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "PrimitiveParameterExpression`1", feature = "System+Linq+Expressions+PrimitiveParameterExpression_1")]
    class PrimitiveParameterExpression_1<T>: crate::System::Linq::Expressions::ParameterExpression {
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
