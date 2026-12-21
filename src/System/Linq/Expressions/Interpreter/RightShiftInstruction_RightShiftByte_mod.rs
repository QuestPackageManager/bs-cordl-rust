use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftByte"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "RightShiftInstruction/RightShiftByte", feature = "System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftByte")]
    class RightShiftInstruction_RightShiftByte: crate::System::Linq::Expressions::Interpreter::RightShiftInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
