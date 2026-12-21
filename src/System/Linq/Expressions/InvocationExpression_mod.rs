use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+InvocationExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "InvocationExpression", feature = "System+Linq+Expressions+InvocationExpression")]
    class InvocationExpression: crate::System::Linq::Expressions::Expression {
        implements {
            crate::System::Linq::Expressions::IArgumentProvider,
        }
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
            pub _Expression_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(12) fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, returnType: __il::Gc<crate::System::Type>);
            virtual(14) fn Rewrite(lambda: __il::Gc<crate::System::Linq::Expressions::Expression>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::InvocationExpression>;
            inst fn _ctor(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, returnType: __il::Gc<crate::System::Type>) = ".ctor";
            virtual(13) fn get_ArgumentCount() -> i32;
            inst fn get_Expression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
