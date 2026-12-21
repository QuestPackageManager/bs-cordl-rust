use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementDouble"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "IncrementInstruction/IncrementDouble", feature = "System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementDouble")]
    class IncrementInstruction_IncrementDouble: crate::System::Linq::Expressions::Interpreter::IncrementInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
