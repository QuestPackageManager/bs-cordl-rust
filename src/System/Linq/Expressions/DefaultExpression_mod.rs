use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+DefaultExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "DefaultExpression", feature = "System+Linq+Expressions+DefaultExpression")]
    class DefaultExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
