use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+InvocationExpressionN")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "InvocationExpressionN", feature = "System+Linq+Expressions+InvocationExpressionN")]
    class InvocationExpressionN: crate::System::Linq::Expressions::InvocationExpression {
        fields {
            pub _arguments: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>,
        }
        methods {
            virtual(12) fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(lambda: __il::Gc<crate::System::Linq::Expressions::Expression>, arguments: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>, returnType: __il::Gc<crate::System::Type>);
            virtual(14) fn Rewrite(lambda: __il::Gc<crate::System::Linq::Expressions::Expression>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::InvocationExpression>;
            inst fn _ctor(lambda: __il::Gc<crate::System::Linq::Expressions::Expression>, arguments: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>, returnType: __il::Gc<crate::System::Type>) = ".ctor";
            virtual(13) fn get_ArgumentCount() -> i32;
        }
    }
}
