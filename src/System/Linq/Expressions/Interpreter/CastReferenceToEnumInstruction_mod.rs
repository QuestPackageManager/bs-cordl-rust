use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+CastReferenceToEnumInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "CastReferenceToEnumInstruction", feature = "System+Linq+Expressions+Interpreter+CastReferenceToEnumInstruction")]
    class CastReferenceToEnumInstruction: crate::System::Linq::Expressions::Interpreter::CastInstruction {
        fields {
            pub _t: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(t: __il::Gc<crate::System::Type>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(t: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
