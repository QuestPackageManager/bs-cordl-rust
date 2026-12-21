use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Scope1")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Scope1", feature = "System+Linq+Expressions+Scope1")]
    class Scope1: crate::System::Linq::Expressions::ScopeExpression {
        fields {
            pub _body: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(10) fn GetExpression(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(12) fn GetOrMakeExpressions() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            ctor fn New_Expression0(variables: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, body: __il::Gc<crate::System::Linq::Expressions::Expression>);
            ctor fn New_Il2CppObject1(variables: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, body: __il::Gc<__il::Il2CppObject>);
            virtual(14) fn Rewrite(variables: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression>;
            inst fn _ctor_Expression0(variables: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, body: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            inst fn _ctor_Il2CppObject1(variables: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, body: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(11) fn get_ExpressionCount() -> i32;
        }
    }
}
