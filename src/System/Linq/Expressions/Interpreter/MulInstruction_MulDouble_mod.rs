use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+MulInstruction+MulDouble")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "MulInstruction/MulDouble", feature = "System+Linq+Expressions+Interpreter+MulInstruction+MulDouble")]
    class MulInstruction_MulDouble: crate::System::Linq::Expressions::Interpreter::MulInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
