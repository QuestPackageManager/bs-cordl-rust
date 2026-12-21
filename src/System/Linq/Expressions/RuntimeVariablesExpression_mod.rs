use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+RuntimeVariablesExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "RuntimeVariablesExpression", feature = "System+Linq+Expressions+RuntimeVariablesExpression")]
    class RuntimeVariablesExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Variables_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>,
        }
        methods {
            inst fn get_Variables() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>;
        }
    }
}
