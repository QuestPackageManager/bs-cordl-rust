use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NegateInstruction+NegateSingle")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NegateInstruction/NegateSingle", feature = "System+Linq+Expressions+Interpreter+NegateInstruction+NegateSingle")]
    class NegateInstruction_NegateSingle: crate::System::Linq::Expressions::Interpreter::NegateInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
