use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+OrInstruction+OrBoolean")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "OrInstruction/OrBoolean", feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrBoolean")]
    class OrInstruction_OrBoolean: crate::System::Linq::Expressions::Interpreter::OrInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
