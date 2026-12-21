use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+MulInstruction+MulInt16")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "MulInstruction/MulInt16", feature = "System+Linq+Expressions+Interpreter+MulInstruction+MulInt16")]
    class MulInstruction_MulInt16: crate::System::Linq::Expressions::Interpreter::MulInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
