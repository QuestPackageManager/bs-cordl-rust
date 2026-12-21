use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+AddInstruction+AddDouble")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "AddInstruction/AddDouble", feature = "System+Linq+Expressions+Interpreter+AddInstruction+AddDouble")]
    class AddInstruction_AddDouble: crate::System::Linq::Expressions::Interpreter::AddInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
