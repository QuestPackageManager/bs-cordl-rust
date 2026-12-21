use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+HasValue"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NullableMethodCallInstruction/HasValue", feature = "System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+HasValue")]
    class NullableMethodCallInstruction_HasValue: crate::System::Linq::Expressions::Interpreter::NullableMethodCallInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
