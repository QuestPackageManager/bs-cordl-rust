use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+NewArrayExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "NewArrayExpression", feature = "System+Linq+Expressions+NewArrayExpression")]
    class NewArrayExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
            pub _Expressions_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            static fn Make(nodeType: crate::System::Linq::Expressions::ExpressionType, _cordl_type: __il::Gc<crate::System::Type>, expressions: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::NewArrayExpression>;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, expressions: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>);
            inst fn Update(expressions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::NewArrayExpression>;
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, expressions: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) = ".ctor";
            inst fn get_Expressions() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
