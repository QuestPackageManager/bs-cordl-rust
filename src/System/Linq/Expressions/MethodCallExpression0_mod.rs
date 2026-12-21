use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MethodCallExpression0")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MethodCallExpression0", feature = "System+Linq+Expressions+MethodCallExpression0")]
    class MethodCallExpression0: crate::System::Linq::Expressions::MethodCallExpression {
        implements {
            crate::System::Linq::Expressions::IArgumentProvider,
        }
        methods {
            virtual(14) fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(method: __il::Gc<crate::System::Reflection::MethodInfo>);
            virtual(13) fn Rewrite(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, args: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression>;
            inst fn _ctor(method: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
            virtual(15) fn get_ArgumentCount() -> i32;
        }
    }
}
