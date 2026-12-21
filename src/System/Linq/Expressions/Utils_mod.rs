use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Utils")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Utils", feature = "System+Linq+Expressions+Utils")]
    class Utils: __il::Il2CppObject {
        methods {
            static fn Constant__cordl_bool0(value: bool) -> __il::Gc<crate::System::Linq::Expressions::ConstantExpression> = "Constant";
            static fn Constant_i32_1(value: i32) -> __il::Gc<crate::System::Linq::Expressions::ConstantExpression> = "Constant";
        }
    }
}
