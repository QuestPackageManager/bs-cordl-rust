use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+OrInstruction+OrByte")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "OrInstruction/OrByte", feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrByte")]
    class OrInstruction_OrByte: crate::System::Linq::Expressions::Interpreter::OrInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
