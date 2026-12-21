use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+MethodInfoCallInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "MethodInfoCallInstruction", feature = "System+Linq+Expressions+Interpreter+MethodInfoCallInstruction")]
    class MethodInfoCallInstruction: crate::System::Linq::Expressions::Interpreter::CallInstruction {
        fields {
            pub _target: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub _argumentCount: i32,
        }
        methods {
            inst fn GetArgs(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>, first: i32, skip: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            ctor fn New(target: __il::Gc<crate::System::Reflection::MethodInfo>, argumentCount: i32);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(target: __il::Gc<crate::System::Reflection::MethodInfo>, argumentCount: i32) = ".ctor";
            virtual(11) fn get_ArgumentCount() -> i32;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
