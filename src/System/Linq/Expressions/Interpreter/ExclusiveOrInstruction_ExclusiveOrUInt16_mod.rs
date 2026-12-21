use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+ExclusiveOrInstruction+ExclusiveOrUInt16"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ExclusiveOrInstruction/ExclusiveOrUInt16", feature = "System+Linq+Expressions+Interpreter+ExclusiveOrInstruction+ExclusiveOrUInt16")]
    class ExclusiveOrInstruction_ExclusiveOrUInt16: crate::System::Linq::Expressions::Interpreter::ExclusiveOrInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
