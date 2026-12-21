use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MethodCallExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MethodCallExpression", feature = "System+Linq+Expressions+MethodCallExpression")]
    class MethodCallExpression: crate::System::Linq::Expressions::Expression {
        implements {
            crate::System::Linq::Expressions::IArgumentProvider,
        }
        fields {
            pub _Method_k__BackingField: __il::Gc<crate::System::Reflection::MethodInfo>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(14) fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(12) fn GetInstance() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(method: __il::Gc<crate::System::Reflection::MethodInfo>);
            virtual(13) fn Rewrite(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, args: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression>;
            inst fn _ctor(method: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
            virtual(15) fn get_ArgumentCount() -> i32;
            inst fn get_Method() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Object() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
