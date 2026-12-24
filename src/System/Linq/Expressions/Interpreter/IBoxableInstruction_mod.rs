use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+IBoxableInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "IBoxableInstruction", feature = "System+Linq+Expressions+Interpreter+IBoxableInstruction")]
    interface IBoxableInstruction, contract = IBoxableInstruction_Methods {
        methods {
            virtual(0) fn BoxIfIndexMatches(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
        }
    }
}
