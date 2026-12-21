use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+UnaryExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "UnaryExpression", feature = "System+Linq+Expressions+UnaryExpression")]
    class UnaryExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
            pub _NodeType_k__BackingField: crate::System::Linq::Expressions::ExpressionType,
            pub _Operand_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _Method_k__BackingField: __il::Gc<crate::System::Reflection::MethodInfo>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn FunctionalOp(operand: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            ctor fn New(nodeType: crate::System::Linq::Expressions::ExpressionType, expression: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>);
            virtual(7) fn Reduce() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn ReduceIndex() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn ReduceMember() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn ReduceVariable() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn Update(operand: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            inst fn _ctor(nodeType: crate::System::Linq::Expressions::ExpressionType, expression: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
            virtual(6) fn get_CanReduce() -> bool;
            inst fn get_IsLifted() -> bool;
            inst fn get_IsLiftedToNull() -> bool;
            inst fn get_IsPrefix() -> bool;
            inst fn get_Method() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Operand() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
