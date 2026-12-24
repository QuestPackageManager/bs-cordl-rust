use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+CallInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "CallInstruction", feature = "System+Linq+Expressions+Interpreter+CallInstruction")]
    class CallInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = CallInstruction_Methods {
        methods {
            static fn ArrayItemSetter1(array: __il::Gc<crate::System::Array>, index0: i32, value: __il::Gc<__il::Il2CppObject>);
            static fn ArrayItemSetter2(array: __il::Gc<crate::System::Array>, index0: i32, index1: i32, value: __il::Gc<__il::Il2CppObject>);
            static fn ArrayItemSetter3(array: __il::Gc<crate::System::Array>, index0: i32, index1: i32, index2: i32, value: __il::Gc<__il::Il2CppObject>);
            static fn Create_Il2CppArray1(info: __il::Gc<crate::System::Reflection::MethodInfo>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::CallInstruction> = "Create";
            static fn Create_MethodInfo0(info: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::CallInstruction> = "Create";
            static fn GetArrayAccessor(info: __il::Gc<crate::System::Reflection::MethodInfo>, argumentCount: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::CallInstruction>;
            inst fn InterpretLambdaInvoke(targetLambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            static fn TryGetLightLambdaTarget(instance: __il::Gc<__il::Il2CppObject>, lightLambda: __il::ByRefMut<__il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>>) -> bool;
            inst fn _ctor() = ".ctor";
            abstract(11) fn get_ArgumentCount() -> i32;
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
