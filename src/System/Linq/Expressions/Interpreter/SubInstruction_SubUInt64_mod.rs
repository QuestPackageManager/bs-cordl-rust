use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+SubInstruction+SubUInt64")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "SubInstruction/SubUInt64", feature = "System+Linq+Expressions+Interpreter+SubInstruction+SubUInt64")]
    class SubInstruction_SubUInt64: crate::System::Linq::Expressions::Interpreter::SubInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
