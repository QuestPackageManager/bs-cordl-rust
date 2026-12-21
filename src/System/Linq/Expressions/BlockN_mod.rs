use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+BlockN")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "BlockN", feature = "System+Linq+Expressions+BlockN")]
    class BlockN: crate::System::Linq::Expressions::BlockExpression {
        fields {
            pub _expressions: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>,
        }
        methods {
            virtual(10) fn GetExpression(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(12) fn GetOrMakeExpressions() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            ctor fn New(expressions: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>);
            virtual(14) fn Rewrite(variables: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression>;
            inst fn _ctor(expressions: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) = ".ctor";
            virtual(11) fn get_ExpressionCount() -> i32;
        }
    }
}
