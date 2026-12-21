use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+MulInstruction+MulSingle")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "MulInstruction/MulSingle", feature = "System+Linq+Expressions+Interpreter+MulInstruction+MulSingle")]
    class MulInstruction_MulSingle: crate::System::Linq::Expressions::Interpreter::MulInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
