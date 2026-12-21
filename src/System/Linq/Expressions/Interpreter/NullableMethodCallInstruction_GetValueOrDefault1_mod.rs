use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+GetValueOrDefault1"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NullableMethodCallInstruction/GetValueOrDefault1", feature = "System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+GetValueOrDefault1")]
    class NullableMethodCallInstruction_GetValueOrDefault1: crate::System::Linq::Expressions::Interpreter::NullableMethodCallInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
        }
    }
}
