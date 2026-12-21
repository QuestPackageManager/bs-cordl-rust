use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+DivInstruction+DivDouble")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "DivInstruction/DivDouble", feature = "System+Linq+Expressions+Interpreter+DivInstruction+DivDouble")]
    class DivInstruction_DivDouble: crate::System::Linq::Expressions::Interpreter::DivInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
