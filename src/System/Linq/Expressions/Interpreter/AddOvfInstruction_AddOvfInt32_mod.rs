use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+AddOvfInstruction+AddOvfInt32")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "AddOvfInstruction/AddOvfInt32", feature = "System+Linq+Expressions+Interpreter+AddOvfInstruction+AddOvfInt32")]
    class AddOvfInstruction_AddOvfInt32: crate::System::Linq::Expressions::Interpreter::AddOvfInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
