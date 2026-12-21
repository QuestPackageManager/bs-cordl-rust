use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+InstructionArray")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InstructionArray", feature = "System+Linq+Expressions+Interpreter+InstructionArray")]
    struct InstructionArray {
        fields {
            pub MaxStackDepth: i32,
            pub MaxContinuationDepth: i32,
            pub Instructions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>>>,
            pub Objects: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub Labels: __il::Gc<__il::Il2CppArray<crate::System::Linq::Expressions::Interpreter::RuntimeLabel>>,
            pub DebugCookies: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Collections::Generic::KeyValuePair_2<i32, __il::Gc<__il::Il2CppObject>>>>,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+InstructionArray+DebugView")]
            pub DebugView = crate::System::Linq::Expressions::Interpreter::InstructionArray_DebugView;
        }
        methods {
            inst fn _ctor(maxStackDepth: i32, maxContinuationDepth: i32, instructions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>>>, objects: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, labels: __il::Gc<__il::Il2CppArray<crate::System::Linq::Expressions::Interpreter::RuntimeLabel>>, debugCookies: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Collections::Generic::KeyValuePair_2<i32, __il::Gc<__il::Il2CppObject>>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+InstructionArray+DebugView")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InstructionArray/DebugView", feature = "System+Linq+Expressions+Interpreter+InstructionArray+DebugView")]
    class InstructionArray_DebugView: __il::Il2CppObject {
        fields {
            pub _array: crate::System::Linq::Expressions::Interpreter::InstructionArray,
        }
        methods {
            inst fn GetInstructionViews(includeDebugCookies: bool) -> __il::Gc<__il::Il2CppArray<crate::System::Linq::Expressions::Interpreter::InstructionList_DebugView_InstructionView>>;
            ctor fn New(array: crate::System::Linq::Expressions::Interpreter::InstructionArray);
            inst fn _GetInstructionViews_b__4_0(index: i32) -> i32 = "<GetInstructionViews>b__4_0";
            inst fn _ctor(array: crate::System::Linq::Expressions::Interpreter::InstructionArray) = ".ctor";
        }
    }
}
