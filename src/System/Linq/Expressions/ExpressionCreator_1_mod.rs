use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ExpressionCreator_1")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ExpressionCreator`1", feature = "System+Linq+Expressions+ExpressionCreator_1")]
    class ExpressionCreator_1<TDelegate>: __il::Il2CppObject {
        methods {
            static fn CreateExpressionFunc(body: __il::Gc<crate::System::Linq::Expressions::Expression>, name: __il::Gc<__il::Il2CppString>, tailCall: bool, parameters: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<crate::System::Linq::Expressions::LambdaExpression>;
        }
    }
}
