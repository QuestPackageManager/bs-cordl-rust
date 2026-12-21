use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+AndInstruction+AndUInt16")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "AndInstruction/AndUInt16", feature = "System+Linq+Expressions+Interpreter+AndInstruction+AndUInt16")]
    class AndInstruction_AndUInt16: crate::System::Linq::Expressions::Interpreter::AndInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
