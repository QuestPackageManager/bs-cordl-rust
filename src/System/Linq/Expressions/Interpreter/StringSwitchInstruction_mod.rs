use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+StringSwitchInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "StringSwitchInstruction", feature = "System+Linq+Expressions+Interpreter+StringSwitchInstruction")]
    class StringSwitchInstruction: crate::System::Linq::Expressions::Interpreter::Instruction {
        fields {
            pub _cases: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
            pub _nullCase: __il::Gc<crate::System::Runtime::CompilerServices::StrongBox_1<i32>>,
        }
        methods {
            ctor fn New(cases: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>, nullCase: __il::Gc<crate::System::Runtime::CompilerServices::StrongBox_1<i32>>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(cases: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>, nullCase: __il::Gc<crate::System::Runtime::CompilerServices::StrongBox_1<i32>>) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
