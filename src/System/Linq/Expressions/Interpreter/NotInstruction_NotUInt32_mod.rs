use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NotInstruction+NotUInt32")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NotInstruction/NotUInt32", feature = "System+Linq+Expressions+Interpreter+NotInstruction+NotUInt32")]
    class NotInstruction_NotUInt32: crate::System::Linq::Expressions::Interpreter::NotInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
