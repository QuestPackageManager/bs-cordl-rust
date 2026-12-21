use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+MulOvfInstruction+MulOvfUInt64")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "MulOvfInstruction/MulOvfUInt64", feature = "System+Linq+Expressions+Interpreter+MulOvfInstruction+MulOvfUInt64")]
    class MulOvfInstruction_MulOvfUInt64: crate::System::Linq::Expressions::Interpreter::MulOvfInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
