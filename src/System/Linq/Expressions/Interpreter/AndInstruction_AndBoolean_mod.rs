use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+AndInstruction+AndBoolean")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "AndInstruction/AndBoolean", feature = "System+Linq+Expressions+Interpreter+AndInstruction+AndBoolean")]
    class AndInstruction_AndBoolean: crate::System::Linq::Expressions::Interpreter::AndInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
