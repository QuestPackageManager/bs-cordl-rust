use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression0_1")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression0`1", feature = "System+Linq+Expressions+Expression0_1")]
    class Expression0_1<TDelegate>: crate::System::Linq::Expressions::Expression_1<TDelegate> {
        methods {
            virtual(16) fn GetParameter(index: i32) -> __il::Gc<crate::System::Linq::Expressions::ParameterExpression>;
            ctor fn New(body: __il::Gc<crate::System::Linq::Expressions::Expression>);
            virtual(18) fn Rewrite(body: __il::Gc<crate::System::Linq::Expressions::Expression>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<crate::System::Linq::Expressions::Expression_1<TDelegate>>;
            inst fn _ctor(body: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            virtual(17) fn get_ParameterCount() -> i32;
        }
    }
}
