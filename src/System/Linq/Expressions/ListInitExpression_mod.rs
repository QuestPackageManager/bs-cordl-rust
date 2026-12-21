use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ListInitExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ListInitExpression", feature = "System+Linq+Expressions+ListInitExpression")]
    class ListInitExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _NewExpression_k__BackingField: __il::Gc<crate::System::Linq::Expressions::NewExpression>,
            pub _Initializers_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ElementInit>>>,
        }
        methods {
            inst fn get_Initializers() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ElementInit>>>;
            inst fn get_NewExpression() -> __il::Gc<crate::System::Linq::Expressions::NewExpression>;
        }
    }
}
