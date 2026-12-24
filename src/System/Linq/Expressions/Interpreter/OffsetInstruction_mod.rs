use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+OffsetInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "OffsetInstruction", feature = "System+Linq+Expressions+Interpreter+OffsetInstruction")]
    class OffsetInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = OffsetInstruction_Methods {
        fields {
            pub _offset: i32,
        }
        methods {
            inst fn Fixup(offset: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            ctor fn New();
            virtual(10) fn ToDebugString(instructionIndex: i32, cookie: __il::Gc<__il::Il2CppObject>, labelIndexer: __il::Gc<crate::System::Func_2<i32, i32>>, objects: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            abstract(11) fn get_Cache() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>>>;
        }
    }
}
