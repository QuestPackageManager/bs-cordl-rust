use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ScopeWithType")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ScopeWithType", feature = "System+Linq+Expressions+ScopeWithType")]
    class ScopeWithType: crate::System::Linq::Expressions::ScopeN {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(variables: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, expressions: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>, _cordl_type: __il::Gc<crate::System::Type>);
            virtual(14) fn Rewrite(variables: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression>;
            inst fn _ctor(variables: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, expressions: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
