use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+AddInstruction+AddInt16")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "AddInstruction/AddInt16", feature = "System+Linq+Expressions+Interpreter+AddInstruction+AddInt16")]
    class AddInstruction_AddInt16: crate::System::Linq::Expressions::Interpreter::AddInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
