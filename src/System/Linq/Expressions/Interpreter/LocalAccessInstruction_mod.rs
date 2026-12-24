use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LocalAccessInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LocalAccessInstruction", feature = "System+Linq+Expressions+Interpreter+LocalAccessInstruction")]
    class LocalAccessInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = LocalAccessInstruction_Methods {
        fields {
            pub _index: i32,
        }
        methods {
            ctor fn New(index: i32);
            virtual(10) fn ToDebugString(instructionIndex: i32, cookie: __il::Gc<__il::Il2CppObject>, labelIndexer: __il::Gc<crate::System::Func_2<i32, i32>>, objects: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(index: i32) = ".ctor";
        }
    }
}
