use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+CastInstruction+CastInstructionNoT+Ref"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "CastInstruction/CastInstructionNoT/Ref", feature = "System+Linq+Expressions+Interpreter+CastInstruction+CastInstructionNoT+Ref")]
    class CastInstruction_CastInstructionNoT_Ref: crate::System::Linq::Expressions::Interpreter::CastInstruction_CastInstructionNoT {
        methods {
            virtual(11) fn ConvertNull(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>);
            ctor fn New(t: __il::Gc<crate::System::Type>);
            inst fn _ctor(t: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
