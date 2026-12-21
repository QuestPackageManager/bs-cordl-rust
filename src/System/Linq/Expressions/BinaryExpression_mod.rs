use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+BinaryExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "BinaryExpression", feature = "System+Linq+Expressions+BinaryExpression")]
    class BinaryExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Right_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _Left_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            static fn GetBinaryOpFromAssignmentOp(op: crate::System::Linq::Expressions::ExpressionType) -> crate::System::Linq::Expressions::ExpressionType;
            virtual(11) fn GetConversion() -> __il::Gc<crate::System::Linq::Expressions::LambdaExpression>;
            virtual(10) fn GetMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn IsOpAssignment(op: crate::System::Linq::Expressions::ExpressionType) -> bool;
            ctor fn New(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>);
            virtual(7) fn Reduce() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn ReduceIndex() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn ReduceMember() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn ReduceUserdefinedLifted() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn ReduceVariable() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn Update(left: __il::Gc<crate::System::Linq::Expressions::Expression>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            inst fn _ctor(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            virtual(6) fn get_CanReduce() -> bool;
            inst fn get_Conversion() -> __il::Gc<crate::System::Linq::Expressions::LambdaExpression>;
            inst fn get_IsLifted() -> bool;
            inst fn get_IsLiftedLogical() -> bool;
            inst fn get_IsLiftedToNull() -> bool;
            inst fn get_IsReferenceComparison() -> bool;
            inst fn get_Left() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Method() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_Right() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
        }
    }
}
