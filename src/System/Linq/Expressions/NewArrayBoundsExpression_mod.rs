use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+NewArrayBoundsExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "NewArrayBoundsExpression", feature = "System+Linq+Expressions+NewArrayBoundsExpression")]
    class NewArrayBoundsExpression: crate::System::Linq::Expressions::NewArrayExpression {
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, expressions: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, expressions: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) = ".ctor";
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
        }
    }
}
