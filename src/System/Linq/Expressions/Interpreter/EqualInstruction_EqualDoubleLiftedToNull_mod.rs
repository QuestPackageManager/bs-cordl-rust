use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+EqualInstruction+EqualDoubleLiftedToNull"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "EqualInstruction/EqualDoubleLiftedToNull", feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualDoubleLiftedToNull")]
    class EqualInstruction_EqualDoubleLiftedToNull: crate::System::Linq::Expressions::Interpreter::EqualInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
