use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ScopeExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ScopeExpression", feature = "System+Linq+Expressions+ScopeExpression")]
    class ScopeExpression: crate::System::Linq::Expressions::BlockExpression {
        fields {
            pub _variables: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>,
        }
        methods {
            virtual(13) fn GetOrMakeVariables() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>;
            ctor fn New(variables: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>);
            inst fn ReuseOrValidateVariables(variables: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>;
            inst fn _ctor(variables: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) = ".ctor";
            inst fn get_VariablesList() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>;
        }
    }
}
