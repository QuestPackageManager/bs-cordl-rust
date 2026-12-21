use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+OrInstruction+OrSByte")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "OrInstruction/OrSByte", feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrSByte")]
    class OrInstruction_OrSByte: crate::System::Linq::Expressions::Interpreter::OrInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
