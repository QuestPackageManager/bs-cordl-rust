use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NotInstruction+NotSByte")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NotInstruction/NotSByte", feature = "System+Linq+Expressions+Interpreter+NotInstruction+NotSByte")]
    class NotInstruction_NotSByte: crate::System::Linq::Expressions::Interpreter::NotInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
