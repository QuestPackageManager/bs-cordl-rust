use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+InterpretedFrame")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InterpretedFrame", feature = "System+Linq+Expressions+Interpreter+InterpretedFrame")]
    class InterpretedFrame: __il::Il2CppObject {
        fields {
            pub Interpreter: __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>,
            pub _parent: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>,
            pub _continuations: __il::Gc<__il::Il2CppArray<i32>>,
            pub _continuationIndex: i32,
            pub _pendingContinuation: i32,
            pub _pendingValue: __il::Gc<__il::Il2CppObject>,
            pub Data: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub Closure: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>>>,
            pub StackIndex: i32,
            pub InstructionIndex: i32,
        }
        methods {
            inst fn Dup();
            inst fn Enter() -> __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>;
            inst fn GetDebugInfo(instructionIndex: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>;
            inst fn GetStackTraceDebugInfo() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Linq::Expressions::Interpreter::InterpretedFrameInfo>>;
            inst fn Goto(labelIndex: i32, value: __il::Gc<__il::Il2CppObject>, gotoExceptionHandler: bool) -> i32;
            inst fn IsJumpHappened() -> bool;
            inst fn Leave(prevFrame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>);
            ctor fn New(interpreter: __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>, closure: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>>>);
            inst fn Peek() -> __il::Gc<__il::Il2CppObject>;
            inst fn Pop() -> __il::Gc<__il::Il2CppObject>;
            inst fn PopPendingContinuation();
            inst fn PushContinuation(continuation: i32);
            inst fn PushPendingContinuation();
            inst fn Push_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "Push";
            inst fn Push__cordl_bool1(value: bool) = "Push";
            inst fn Push_i16_5(value: i16) = "Push";
            inst fn Push_i32_2(value: i32) = "Push";
            inst fn Push_i8_4(value: i8) = "Push";
            inst fn Push_u16_6(value: u16) = "Push";
            inst fn Push_u8_3(value: u8) = "Push";
            inst fn RemoveContinuation();
            inst fn SaveTraceToException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetStackDepth(depth: i32);
            inst fn YieldToCurrentContinuation() -> i32;
            inst fn YieldToPendingContinuation() -> i32;
            inst fn _ctor(interpreter: __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>, closure: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>>>) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Parent() -> __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>;
        }
    }
}
