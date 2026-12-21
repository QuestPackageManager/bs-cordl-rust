use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+BlockExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "BlockExpression", feature = "System+Linq+Expressions+BlockExpression")]
    class BlockExpression: crate::System::Linq::Expressions::Expression {
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(10) fn GetExpression(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(12) fn GetOrMakeExpressions() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            virtual(13) fn GetOrMakeVariables() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>;
            ctor fn New();
            static fn ReturnReadOnlyExpressions(provider: __il::Gc<crate::System::Linq::Expressions::BlockExpression>, collection: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            virtual(14) fn Rewrite(variables: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression>;
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_ExpressionCount() -> i32;
            inst fn get_Expressions() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            virtual(5) fn get_Type() -> __il::Gc<crate::System::Type>;
            inst fn get_Variables() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>;
        }
    }
}
