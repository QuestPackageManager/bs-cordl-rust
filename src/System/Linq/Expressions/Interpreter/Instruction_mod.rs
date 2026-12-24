use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+Instruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "Instruction", feature = "System+Linq+Expressions+Interpreter+Instruction")]
    class Instruction: __il::Il2CppObject, contract = Instruction_Methods {
        methods {
            ctor fn New();
            static fn NullCheck(o: __il::Gc<__il::Il2CppObject>);
            abstract(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            virtual(10) fn ToDebugString(instructionIndex: i32, cookie: __il::Gc<__il::Il2CppObject>, labelIndexer: __il::Gc<crate::System::Func_2<i32, i32>>, objects: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_ConsumedContinuations() -> i32;
            virtual(4) fn get_ConsumedStack() -> i32;
            inst fn get_ContinuationsBalance() -> i32;
            abstract(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_ProducedContinuations() -> i32;
            virtual(5) fn get_ProducedStack() -> i32;
            inst fn get_StackBalance() -> i32;
        }
    }
}
