use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementSingle"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "DecrementInstruction/DecrementSingle", feature = "System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementSingle")]
    class DecrementInstruction_DecrementSingle: crate::System::Linq::Expressions::Interpreter::DecrementInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
