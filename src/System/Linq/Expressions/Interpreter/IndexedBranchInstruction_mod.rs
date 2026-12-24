use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+IndexedBranchInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "IndexedBranchInstruction", feature = "System+Linq+Expressions+Interpreter+IndexedBranchInstruction")]
    class IndexedBranchInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = IndexedBranchInstruction_Methods {
        fields {
            pub _labelIndex: i32,
        }
        methods {
            inst fn GetLabel(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> crate::System::Linq::Expressions::Interpreter::RuntimeLabel;
            ctor fn New(labelIndex: i32);
            virtual(10) fn ToDebugString(instructionIndex: i32, cookie: __il::Gc<__il::Il2CppObject>, labelIndexer: __il::Gc<crate::System::Func_2<i32, i32>>, objects: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(labelIndex: i32) = ".ctor";
        }
    }
}
