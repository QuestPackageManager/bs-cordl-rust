use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+EqualInstruction+EqualReference")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "EqualInstruction/EqualReference", feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualReference")]
    class EqualInstruction_EqualReference: crate::System::Linq::Expressions::Interpreter::EqualInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
