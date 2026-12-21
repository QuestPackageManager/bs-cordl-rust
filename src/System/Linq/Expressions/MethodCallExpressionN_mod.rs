use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MethodCallExpressionN")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MethodCallExpressionN", feature = "System+Linq+Expressions+MethodCallExpressionN")]
    class MethodCallExpressionN: crate::System::Linq::Expressions::MethodCallExpression {
        implements {
            crate::System::Linq::Expressions::IArgumentProvider,
        }
        fields {
            pub _arguments: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>,
        }
        methods {
            virtual(14) fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(method: __il::Gc<crate::System::Reflection::MethodInfo>, args: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>);
            virtual(13) fn Rewrite(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, args: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression>;
            inst fn _ctor(method: __il::Gc<crate::System::Reflection::MethodInfo>, args: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) = ".ctor";
            virtual(15) fn get_ArgumentCount() -> i32;
        }
    }
}
