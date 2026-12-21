use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+EqualInstruction+EqualByteLiftedToNull"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "EqualInstruction/EqualByteLiftedToNull", feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualByteLiftedToNull")]
    class EqualInstruction_EqualByteLiftedToNull: crate::System::Linq::Expressions::Interpreter::EqualInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
