use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementSingle"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "IncrementInstruction/IncrementSingle", feature = "System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementSingle")]
    class IncrementInstruction_IncrementSingle: crate::System::Linq::Expressions::Interpreter::IncrementInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
