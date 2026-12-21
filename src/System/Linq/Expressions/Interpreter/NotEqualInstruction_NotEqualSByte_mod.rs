use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualSByte"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NotEqualInstruction/NotEqualSByte", feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualSByte")]
    class NotEqualInstruction_NotEqualSByte: crate::System::Linq::Expressions::Interpreter::NotEqualInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
