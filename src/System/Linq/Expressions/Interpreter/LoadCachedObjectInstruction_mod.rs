use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LoadCachedObjectInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LoadCachedObjectInstruction", feature = "System+Linq+Expressions+Interpreter+LoadCachedObjectInstruction")]
    class LoadCachedObjectInstruction: crate::System::Linq::Expressions::Interpreter::Instruction {
        fields {
            pub _index: u32,
        }
        methods {
            ctor fn New(index: u32);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            virtual(10) fn ToDebugString(instructionIndex: i32, cookie: __il::Gc<__il::Il2CppObject>, labelIndexer: __il::Gc<crate::System::Func_2<i32, i32>>, objects: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(index: u32) = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
