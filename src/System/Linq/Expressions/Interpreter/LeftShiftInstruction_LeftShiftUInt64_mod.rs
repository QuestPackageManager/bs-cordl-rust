use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+LeftShiftInstruction+LeftShiftUInt64"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LeftShiftInstruction/LeftShiftUInt64", feature = "System+Linq+Expressions+Interpreter+LeftShiftInstruction+LeftShiftUInt64")]
    class LeftShiftInstruction_LeftShiftUInt64: crate::System::Linq::Expressions::Interpreter::LeftShiftInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
