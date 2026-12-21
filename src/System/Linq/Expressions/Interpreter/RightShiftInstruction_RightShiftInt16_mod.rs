use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftInt16"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "RightShiftInstruction/RightShiftInt16", feature = "System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftInt16")]
    class RightShiftInstruction_RightShiftInt16: crate::System::Linq::Expressions::Interpreter::RightShiftInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
