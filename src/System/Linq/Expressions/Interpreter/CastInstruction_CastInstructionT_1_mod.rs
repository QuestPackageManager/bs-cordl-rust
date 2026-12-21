use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+CastInstruction+CastInstructionT_1"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "CastInstruction/CastInstructionT`1", feature = "System+Linq+Expressions+Interpreter+CastInstruction+CastInstructionT_1")]
    class CastInstruction_CastInstructionT_1<T>: crate::System::Linq::Expressions::Interpreter::CastInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
