use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+CastInstruction+CastInstructionNoT"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "CastInstruction/CastInstructionNoT", feature = "System+Linq+Expressions+Interpreter+CastInstruction+CastInstructionNoT")]
    class CastInstruction_CastInstructionNoT: crate::System::Linq::Expressions::Interpreter::CastInstruction, contract = CastInstruction_CastInstructionNoT_Methods {
        fields {
            pub _t: __il::Gc<crate::System::Type>,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+CastInstruction+CastInstructionNoT+Ref")]
            pub Ref = crate::System::Linq::Expressions::Interpreter::CastInstruction_CastInstructionNoT_Ref;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+CastInstruction+CastInstructionNoT+Value")]
            pub Value = crate::System::Linq::Expressions::Interpreter::CastInstruction_CastInstructionNoT_Value;
        }
        methods {
            abstract(11) fn ConvertNull(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>);
            static fn Create(t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::CastInstruction>;
            ctor fn New(t: __il::Gc<crate::System::Type>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(t: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
