use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MemberInitExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MemberInitExpression", feature = "System+Linq+Expressions+MemberInitExpression")]
    class MemberInitExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _NewExpression_k__BackingField: __il::Gc<crate::System::Linq::Expressions::NewExpression>,
            pub _Bindings_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::MemberBinding>>>,
        }
        methods {
            inst fn get_Bindings() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::MemberBinding>>>;
            inst fn get_NewExpression() -> __il::Gc<crate::System::Linq::Expressions::NewExpression>;
        }
    }
}
