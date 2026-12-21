use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementDouble"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "DecrementInstruction/DecrementDouble", feature = "System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementDouble")]
    class DecrementInstruction_DecrementDouble: crate::System::Linq::Expressions::Interpreter::DecrementInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
