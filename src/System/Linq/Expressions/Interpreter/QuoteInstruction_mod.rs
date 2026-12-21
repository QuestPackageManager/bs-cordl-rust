use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+QuoteInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "QuoteInstruction", feature = "System+Linq+Expressions+Interpreter+QuoteInstruction")]
    class QuoteInstruction: crate::System::Linq::Expressions::Interpreter::Instruction {
        fields {
            pub _operand: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _hoistedVariables: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>>>,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+QuoteInstruction+ExpressionQuoter")]
            pub ExpressionQuoter = crate::System::Linq::Expressions::Interpreter::QuoteInstruction_ExpressionQuoter;
        }
        methods {
            ctor fn New(operand: __il::Gc<crate::System::Linq::Expressions::Expression>, hoistedVariables: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>>>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(operand: __il::Gc<crate::System::Linq::Expressions::Expression>, hoistedVariables: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>>>) = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+QuoteInstruction+ExpressionQuoter"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "QuoteInstruction/ExpressionQuoter", feature = "System+Linq+Expressions+Interpreter+QuoteInstruction+ExpressionQuoter")]
    class QuoteInstruction_ExpressionQuoter: crate::System::Linq::Expressions::ExpressionVisitor {
        fields {
            pub _variables: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>>>,
            pub _frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>,
            pub _shadowedVars: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>>>,
        }
        methods {
            inst fn GetBox(variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>) -> __il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>;
            ctor fn New(hoistedVariables: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>>>, frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>);
            virtual(6) fn VisitBlock(node: __il::Gc<crate::System::Linq::Expressions::BlockExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(22) fn VisitCatchBlock(node: __il::Gc<crate::System::Linq::Expressions::CatchBlock>) -> __il::Gc<crate::System::Linq::Expressions::CatchBlock>;
            virtual(15) fn VisitLambda<T>(node: __il::Gc<crate::System::Linq::Expressions::Expression_1<T>>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(21) fn VisitParameter(node: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn _ctor(hoistedVariables: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>>>, frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) = ".ctor";
        }
    }
}
