use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+AddOvfInstruction+AddOvfUInt16")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "AddOvfInstruction/AddOvfUInt16", feature = "System+Linq+Expressions+Interpreter+AddOvfInstruction+AddOvfUInt16")]
    class AddOvfInstruction_AddOvfUInt16: crate::System::Linq::Expressions::Interpreter::AddOvfInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
