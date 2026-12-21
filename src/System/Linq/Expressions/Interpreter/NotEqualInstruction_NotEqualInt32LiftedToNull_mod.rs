use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt32LiftedToNull"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NotEqualInstruction/NotEqualInt32LiftedToNull", feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt32LiftedToNull")]
    class NotEqualInstruction_NotEqualInt32LiftedToNull: crate::System::Linq::Expressions::Interpreter::NotEqualInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
