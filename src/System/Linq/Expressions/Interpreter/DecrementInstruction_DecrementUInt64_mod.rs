use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementUInt64"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "DecrementInstruction/DecrementUInt64", feature = "System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementUInt64")]
    class DecrementInstruction_DecrementUInt64: crate::System::Linq::Expressions::Interpreter::DecrementInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
